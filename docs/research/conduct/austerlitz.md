# Austerlitz (2 December 1805): unit-level conduct for simulator validation

Companion to `docs/research/battles/agincourt_austerlitz.md` (timeline and strengths, Part B). This file covers unit conduct: formations, frontages, fire, skirmish screens, artillery, cavalry, troop condition, leaders, phase durations, casualties, checkpoints, and the mapping to `crates/sim/src/scenario.rs`.

Tags: **[S]** stated in a fetched source (named). **[K]** background knowledge, not checked here. **[U]** sources disagree or the figure is not found. **[D]** derived by arithmetic from a sourced figure.

## 0. Source access and limits (read first)

- Fetched and used: English Wikipedia "Battle of Austerlitz" (two offsets, 0 and 100000 characters), napoleon-empire.org Austerlitz page, historyofwar.org Austerlitz article, frenchempire.net Austerlitz page, and search snippets (warhistory.org, weaponsandwarfare.com, Wikipedia-derived cavalry pages).
- **Not accessed:** Duffy (*Austerlitz 1805*, 1977), Goetz (*1805 Austerlitz*, 2005), Castle, Bowden, Chandler, Roberts (2014), Sokolov (2019), Mikhailovsky-Danilevsky, Novitsky. The brief names several of these. Without them, unit-level order of battle (regiments, battalions, squadron counts per column), the frontage of each column, and the fire-range detail are **[U]** and need checking against Duffy and Goetz before they become hard assertions.
- Britannica was not fetched. Several sources are popular-history sites with inconsistent figures; these are flagged where they conflict with a more detailed source.

## 1. Strengths (from `battles/agincourt_austerlitz.md` §B2, with additions)

| Item | Figure | Source / tag |
|---|---|---|
| French field army | ~72,000 (text); 65,000–75,000 (infobox) | [S] Wikipedia |
| Allied field army | ~85,000–85,700, ~70% Russian; 73,000–89,000 (infobox) | [S] Wikipedia; napoleon-empire gives 85,700 |
| Allied artillery | 278 cannons (napoleon-empire); 318 guns (Wikipedia text) | [U] |
| Soult's IV Corps | 16,000 in the Pratzen attack (Wikipedia); 23,600 total corps (frenchempire) | [S]/[U] |
| Davout's III Corps | ~6,300 arrived by morning (historyofwar); ~7,000 (Wikipedia) | [S]/[U] |
| Kollowrath's 4th column (Pratzen defence) | 17,000 (napoleon-empire); 23,900 infantry (historyofwar) | [U] |
| Buxhowden's left wing (first three columns) | 30,000 (napoleon-empire) | [S]; Wikipedia gives 43,000 for the left wing [U] |
| Liechtenstein's cavalry column | 7,000 horses (napoleon-empire) | [S] |
| Russian Imperial Guard infantry at Pratzen | 3,000 grenadiers broke the first French line (historyofwar) | [S] |

## 2. Formation and frontage by corps / column / division

Frontage per man is not given in any fetched source. Standard values used as starting points [K]: 0.6 m per file in line (about 2 ft), 0.4 m in close column, 2.5 m per horse in cavalry line.

### 2.1 French: IV Corps (Soult), the Pratzen attack

- **Divisions** named in the Pratzen assault: **Saint-Hilaire** (attacking the Pratzeberg; 10th Line fought off an early Allied attack) and **Vandamme** (attacking the Staré Vinohrady; 24th Light and 4th Line in his sector) [S] historyofwar. Vandamme's sector is the one where the Russian Guard counterattacked.
- **Formation.** Division columns advanced up the slope from the Kobelnitz and Puntowitz ravines [S] napoleon-empire. Column type is not given in fetched sources [U]. Standard Napoleonic attack column for a battalion column is `column` (9 ranks) in the schema library [K]; the schema's `mass_column` (24 ranks) would be too deep for a battalion-column attack.
- **Frontage (derived, [D]).** Not given [U]. A regiment of about 2,000 men in a three-battalion column at 9 ranks is about 80–100 m of front [K].
- **Pace.** Walk up slope; "St Hilaire's division endured attacks on three sides until Soult rushed artillery forward" [S] frenchempire.

### 2.2 French: III Corps (Davout) and the Telnitz/Sokolnitz front

- **Friant's 2nd Division and Bourcier's 4th Dragoon Division** arrived; part of the 1st Division followed, about 6,300 men in total [S] historyofwar.
- **Friant's brigades** counterattacked Telnitz at about 10:00 [S] historyofwar; the 2nd and 3rd brigades of Friant's division launched the counterattack [S].
- **Sokolnitz** was defended by the 26th Light and tirailleurs; the village changed hands several times [S] Wikipedia.
- **Formation.** Not given [U].

### 2.3 Allied columns

- **Wikipedia:** the Allies "deployed most of their troops into four columns that would attack the French right"; infobox lists Advance Guard, First to Fourth Columns, and a Fifth Cavalry Column [S].
- **napoleon-empire:** Left wing 30,000 under Buxhowden (first three columns); centre 17,000 under Kollowrath (fourth column); Liechtenstein's fifth column (cavalry, 7,000 horses); right under Bagration (sixth column); Grand Duke Constantine's seventh column as reserve [S].
- **historyofwar:** the Fourth Column under Kollowrath and Miloradovich had 23,900 infantry [S].
- **Kutuzov** ordered the Fourth Column to turn back and take position north of the Pratzen after it had dropped off the heights [S] historyofwar.
- **Discrepancy:** 17,000 vs 23,900 for the 4th column; 30,000 vs 43,000 for the left wing [U]. Duffy and Goetz would settle this.
- **Frontage.** Not given [U].
- **Schema mapping.** `russian_line` (default `column`, alternative `line3` and `square`), `austrian_line` (default `line3`), `russian_guard_inf`, `russian_guard_cav`, `light_cav` / `dragoon` for Liechtenstein's column [K].

### 2.4 Allied Guard and reserve

- Russian Imperial Guard under Grand Duke Constantine, held in reserve on the Allied right/centre [S]. Constantine "commanded the Guard and counterattacked in Vandamme's sector" [S].

### 2.5 Allied cavalry

- **Russian Guard uhlans** charged Kellermann's light cavalry, which fell back between Lannes and Bernadotte; **Murat** charged the uhlans, which came under French infantry fire and were "wiped out" [S] napoleon-empire. No numbers or formations given [U].
- **Liechtenstein's heavy cavalry** against Kellermann [S] Wikipedia excerpt.
- **Russian Guard cavalry** at Pratzen: see §4.3.

## 3. Fire and skirmish conduct

- **Skirmishers.** Sokolnitz was defended by the 26th Light and tirailleurs (Allied side) [S] Wikipedia. No density figures are given for either side [U].
- **Musketry.** No fetched source gives a fire range, the number of volleys in the Pratzen attack, or the length of each fire exchange [U]. The Pratzen fighting is described as "attacks on three sides" [S] frenchempire, without volley counts.
- **Canister at Sokolnitz.** Przybyszewski reported "fierce and continuous canister fire" [S] Wikipedia (fetched text; the same report is quoted for his rearguard). Langeron ordered a bombardment of the village [S] Wikipedia.
- **Schema.** `attack_style: "fire"` for the Pratzen assault divisions [K]; `fire_range` unset until a source gives a value [U].

## 4. Artillery and cavalry

### 4.1 Artillery

- **Russian artillery** fired on the French square during the Guard counterattack [S] historyofwar.
- **Guard horse artillery** "inflicted heavy casualties on the Russian cavalry and fusiliers" [S] Wikipedia.
- **Artillery quality.** "The artillery of 1805 was the best among the entire continental Coalition, but no better than the French" [S] Wikipedia (Austrian section).
- **Guns abandoned.** Allied artillery was abandoned during the retreat toward Hostieradek and Czeitsch [S] napoleon-empire. The Allied artillery loss total is 185–186 guns (napoleon-empire; Wikipedia gives 186, per Roberts) [S].
- **Gunners sheltering in squares.** Not found in any fetched source [U].
- **Ammunition.** Not given [U].
- **Schema.** `foot_art_9` or `foot_art_12` for the Allied guns, `horse_art` for the Guard horse guns; `ammo` multiplier [K].

### 4.2 Pratzen counterattacks

- **Kollowrath and Miloradovich** counterattacked the Pratzen [U]; napoleon-empire and historyofwar report Kollowrath's column falling back on Kutuzov's order; no counterattack time given [U].
- **Russian Guard infantry** (3,000 grenadiers) broke Vandamme's first French line [S] historyofwar. The brief-era claim that St Hilaire's line was also broken is not in the fetched sources [U].

### 4.3 Russian Guard cavalry counterattack (Vandamme's sector)

Sources disagree on timing, unit strength and outcome:

- **Timing.** The Russian Guard began moving "at around 11.30"; "at around 1pm Constantine was forced to order a full-scale assault on the Staré Vinohrady" [S] historyofwar.
- **Infantry.** 3,000 Russian grenadiers broke the first French line [S] historyofwar.
- **Cavalry.** "The Russian cavalry was then able to break into the French square" and captured the 4th Line's eagle [S] historyofwar. This directly conflicts with the Waterloo-era rule that a square holds against cavalry (see §7).
- **French response.** Rapp with **two squadrons of the Chasseurs of the Guard and one of the Mamelukes** [S] frenchempire; or **4 squadrons (423 men) of Mounted Chasseurs and Mamelukes plus 4 squadrons (706 men) of Grenadiers à Cheval with a Guard horse battery** [S, search snippet from a Wikipedia-derived page]. The Grenadiers charged and clashed with the Russian Chevalier Guard Regiment [S snippet].
- **Outcome.** "In less than ten minutes the Russians broke with 500 dead and 200 taken prisoner" [S] frenchempire; Russian Guard retreated to Krzenowitz, covered by the Guard Hussars [S snippet].
- **Russian squadron count.** "17 squadrons" under Constantine appears only in a popular-history snippet [U].
- **French losses.** "Two of Vandamme's battalions broke and fled" [S] frenchempire.
- **Timing conflict.** frenchempire places the counterattack after Napoleon's order to incline the centre; historyofwar and the brief say ~11:30–13:00 [U].

### 4.4 Gun numbers and losses at the Pratzen

- Not given [U].

## 5. Troop condition

- **Davout's forced march.** "110 km (68 mi) in 48 hours" [S] Wikipedia and napoleon-empire. Men "had 48 hours to march" from Vienna [S] Wikipedia. Davout's corps was "enduring forced marches to arrive at the battlefield by the next morning" [S] frenchempire. Leading units were "exhausted" and "arrived southwest of Telnitz" [S] (search snippet).
- **Fatigue.** Davout's corps arrived tired; "despite an impressive march Davout's corps didn't arrive in time or in enough strength" [S] (search snippet). Exact fatigue values [K].
- **Russian soldier quality.** "A Russian soldier was considered steadfast though, backed by fine artillery crewed by tough gunners" [S] Wikipedia.
- **Austrian troops (motivation_sources_report.md).** Stutterheim, *A Detailed Account of the Battle of Austerlitz* (1806, Pine Coffin transl.) [V, Project Gutenberg 66641]: the Austrian infantry was "composed of the 6th Battalion, recruited, armed, and organized about a month before"; on the Pratzen they attacked "with coolness and intrepidity, although they were entirely composed of new levies"; the Szekler battalions at Telnitz "fought with the greatest obstinacy"; the Austrians "conducted themselves every where with constancy and animation". The whole army was "almost destitute of provisions" at Olmutz. Sim: Austrian (and Kienmayer's Russian) bodies motivation -0.2 -> 0.1, the Allied line's value; Kollowrath's brigades experience 0.35 -> 0 (new levies). Stutterheim is the Austrian official account; Russian accounts that blame the Austrians were not read [U].
- **Cold and frozen water.** Wintry conditions: frozen lakes at Satschan and Menitz (see §6).
- **Przybyszewski's rearguard.** "Many soldiers... engaged in battle from 7 a.m. to 4 p.m., [who] had no cartridges left" [S] Wikipedia (fetched text, quoting his report). Ammunition exhaustion is documented here.
- **Schema.** `fatigue` 0.5–0.6 for Davout's III Corps on arrival (after 110 km) [K]; `rest` 0.3 for Davout, 0.6 for the Allied columns that marched overnight [K]; `ammo` 0.2 for Przybyszewski's rearguard [S-based inference].

## 6. Fog, Satschan and Menitz ponds

### 6.1 Fog timing

- **Thick fog** on the morning of 2 December covered the battlefield [S] frenchempire.
- **Soult's crossing** of the Goldbach "discreetly… around 6 a.m. in the fog" [S] napoleon-empire.
- **Mist rising:** "At eight the mist had begun to rise" [S] frenchempire; "At about 8:45 a.m., the mist was already clearing" [S] Wikipedia.
- **Napoleon's order:** Napoleon asked Soult how long the advance would take; Soult said "less than twenty minutes, sire"; Napoleon waited about fifteen minutes and ordered the attack, at about 09:00 [S] Wikipedia and historyofwar.
- **Valley fog.** The fog covered the valleys, not the Pratzen top (324 m) [S] napoleon-empire gives Pratzen height as 324 m and says it dominates the position by about 40 m. Valley-only fog is a documented condition, which the schema supports via `fog_below`.
- **Brief:** "clears ~08:45" is consistent with [S] Wikipedia.

### 6.2 Pratzen Heights

- **Height.** 324 m above sea level, rising about 40 m above surroundings [S] napoleon-empire. Wikipedia calls it a "gently sloping hill" [S] and gives no height. Santon Hill 210 m and Žuráň 270 m are from the existing battles doc.
- **Size.** Not given [U].
- **Defenders.** Kollowrath's column (17,000 or 23,900; see §2.3) in the centre [S/U]. Allied columns were advancing behind the third column with Alexander and Kutuzov at sunrise [S] napoleon-empire.

### 6.3 Satschan and Menitz ponds

Sources conflict. This is one of the most contested items in the file.

- **Wikipedia (excerpt):** Napoleon's artillery on the Augezd heights, firing at Dokhturov's men on the frozen lakes, broke the ice; men and guns went into the water. Local evidence later suggested Napoleon's account was exaggerated: lakes drained, two or three bodies and about 150 horses found [S]. Estimates of guns lost "38 to over 100" [U].
- **napoleon-empire:** The ice "broke under the weight of the French cannonballs, swallowing up men and guns". No reliable count; figures "greatly overestimated"; "several thousand" claimed in some accounts [S/U].
- **historyofwar:** The 30th Bulletin claimed the ice-breaking killed "some 20,000 Allied troops"; the article calls this "entirely false". After draining, "only two bodies were recovered", "38 guns and 130 horses were found". "Only 5,000 Allied troops were even in the area" [S].
- **frenchempire.net:** describes the frozen lakes where Dokhturov's men were trapped; the ice broke, some wounded drowned, survivors were fired on and surrendered; no figures given [S].
- **Sim status:** treat the ice-loss event as a *contested* outcome. The sim should check two ranges: the lower one (2 bodies, 38 guns, ~150 horses) and the upper one (Wikipedia's 38–100 guns) [U].

## 7. Cavalry conduct vs squares

- **Austerlitz did not have a full Waterloo-era square doctrine** in every corps; the sources do not record Allied or French squares at Austerlitz except the square referred to in historyofwar [U].
- **historyofwar claim** that "the Russian cavalry was then able to break into the French square" [S] conflicts with the sim rule "cavalry alone cannot break a formed square" (`CheckTest::NoBreakInFormation`). The sim needs a flag for this checkpoint. Treat as a grade-C *contested* checkpoint, not a hard failure.
- **Schema.** `auto_square: false` for the 1805 French infantry by default (the Napoleonic drill rule came later in the period) [K]; `auto_square: true` for Russian infantry as the sources say "squares formed" [U].

## 8. Leaders

| Leader | Sourced behaviour | Suggested schema (K) |
|---|---|---|
| **Napoleon** | Waited about 15 minutes after Soult's answer, then ordered the attack [S] Wikipedia. Gave up the Pratzen as bait; the "haste and confusion" order is from a search snippet (warhistory/weaponsandwarfare-type page) [S, secondary]. Ordered his Guard cavalry forward to plug the gap [S] napoleon-empire, frenchempire. "One sharp blow and the war is over" [S] Wikipedia. | skill 0.95, aggression 0.6, initiative 0.5, caution 0.4, charisma 0.9, obedience 0.9 |
| **Soult** | "Less than twenty minutes, sire" [S]; commanded IV Corps in the Pratzen attack [S]. | skill 0.7, aggression 0.7, initiative 0.5, caution 0.5, charisma 0.6, obedience 0.85 [K] |
| **Davout** | Forced march of 110 km in 48 h [S]; arrived with about 6,300 [S]; retook Telnitz [S]. | skill 0.85, aggression 0.6, caution 0.6, obedience 0.9, charisma 0.6 [K] |
| **Kutuzov** | Wounded; ordered the Fourth Column to turn back and take position north of the Pratzen [S] historyofwar; retreated "to the safety of an Austrian unit" [S]. | skill 0.7, aggression 0.2, initiative 0.3, caution 0.95, charisma 0.6, obedience 0.5 [K] |
| **Weyrother** | Author of the Allied plan [S] existing doc / brief. Not described in fetched narrative; behaviour not verified [U]. | skill 0.45, aggression 0.7, initiative 0.2, caution 0.3, obedience 0.85 [K] |
| **Bagration** | Commanded the Allied right with the sixth column [S] napoleon-empire. Conduct not described [U]. | skill 0.85, aggression 0.8, initiative 0.85, caution 0.3, charisma 0.8, obedience 0.5 [K] |
| **Constantine** | Commanded the Guard; ordered the counterattack in Vandamme's sector [S]. | skill 0.45, aggression 0.8, initiative 0.4, caution 0.3, charisma 0.6 [K] |
| **Buxhowden** | Left-wing commander; "fled" with the Allied left [S] Wikipedia excerpt. | skill 0.35, aggression 0.3, caution 0.7, obedience 0.6 [K] |
| **Langeron / Kienmayer** | Commanded the first two columns; both "fled" the southern sector [S] Wikipedia excerpt [U]. | skill 0.5, caution 0.5 [K] |
| **Przybyszewski** | Third column commander; attacked Sokolnitz castle [S]; rearguard fought 7 a.m. to 4 p.m. and reported out of ammunition [S]. | skill 0.7, caution 0.6, courage 0.85 [K] |
| **Friant** | Retook Telnitz and Sokolnitz [S]; launched counterattack at about 10:00 [S]. | skill 0.75, aggression 0.7 [K] |
| **Saint-Hilaire / Vandamme** | Division commanders at the Pratzen [S]. Vandamme's two battalions broke [S]. | Saint-Hilaire skill 0.7; Vandamme skill 0.6 [K] |
| **Rapp** | Led the counterattack with Guard chasseurs and mamelukes against the Russian Guard [S] frenchempire. | skill 0.8, aggression 0.85, leads_from_front true [K] |
| **Murat** | Charged the Russian uhlans and "wiped them out" [S] napoleon-empire. | aggression 0.9, initiative 0.85 [K] |

## 9. Phase durations, casualties and checkpoints

### 9.1 Phases (sim t=0 at 06:00; the existing battles doc uses T=0 at 08:00 for the first contact)

| Phase | Window | Duration | Source status |
|---|---|---|---|
| Allied columns march in the dark and fog | 06:00–08:00 | 2 h | [S] Wikipedia (7:00 start) |
| Telnitz / Sokolnitz first contact | ~08:00 | | [S] Wikipedia |
| Soult crosses the Goldbach | ~06:00–08:00 | | [S] napoleon-empire |
| Mist clears | ~08:00–08:45 | | [S] frenchempire, Wikipedia |
| Napoleon's order to attack | ~09:00 | | [S] Wikipedia, historyofwar |
| IV Corps storms the Pratzen | ~09:00–10:00 | ~1 h | [S] brief/Wikipedia "over an hour" |
| Allied counterattack on the Pratzen | ~10:00–11:00 | | [U] |
| Russian Guard counterattack, Vandamme's sector | ~11:30–13:00 | | [S] historyofwar, [U] |
| Davout's counterattack at Telnitz | ~10:00 | | [S] historyofwar |
| Sokolnitz retaken by French | ~13:00–15:00 | | [S] existing doc / Wikipedia |
| Allied left and centre rout over the ponds | ~14:00–16:30 | | [S] Wikipedia (1400 "dangerously separated") |
| Przybyszewski rearguard | 07:00–16:00 | 9 h | [S] historyofwar (report) |

### 9.2 Casualties

- **Allied total.** 27,000 (16,000 killed/wounded, 11,000 prisoners) [S] napoleon-empire; 36,000 of 89,000 with 186 guns and 45 standards lost [S] Wikipedia; 27,000–36,000 range in the existing doc [S].
- **Russian total.** ~21,000 (Novitsky) to ≥28,000 (Sokolov) [S] existing doc; 11,000 Russian and 4,000 Austrian killed or wounded, 12,000 captured [S] frenchempire.
- **French total.** About 9,000 of 66,000 (about 13%) [S] Wikipedia. Killed 1,305 (historyofwar) to 1,500 (napoleon-empire) to 1,288–1,537 (Roberts/Sokolov, existing doc); wounded about 6,700–7,000 [S]; captured/missing 573–760 [S].
- **Guns.** 185–186 Allied guns captured [S] napoleon-empire, Wikipedia. Pond-specific count 38 guns [S] historyofwar.
- **Standards.** 45 Allied standards [S] Wikipedia.
- **By phase.** Not given in fetched sources [U].
- **By cause.** Pond and ice losses: contested (see §6.3). Canister losses at Sokolnitz: not quantified [U].

### 9.3 Checkpoints (IDs are `CA-*` to avoid collision with the existing `C-B*`)

- **CA-1** First contact on the Allied right (Telnitz) at 08:00 ±15 min. Grade A.
- **CA-2** Mist clears over the Pratzen between 08:00 and 08:50. Grade B.
- **CA-3** IV Corps ordered to attack about 09:00 (within 15 min of mist clearing). Grade B.
- **CA-4** IV Corps holds the Pratzen from 09:00 to at least 10:00 (60 min of combat on the heights). Grade A.
- **CA-5** Allied counterattack on the Pratzen between 10:00 and 11:00 fails. Grade B.
- **CA-6** Russian Guard counterattack on Vandamme's sector between 11:30 and 13:00 [±30 min]. Grade B; the brief and historyofwar agree, the start time differs.
- **CA-7** Russian cavalry "breaks into" a French square at the Guard counterattack [S historyofwar]. Grade C and flagged as contested; the sim should not fail on this alone.
- **CA-8** Sokolnitz changes hands at least three times between 07:00 and 14:00 and is French-held by 14:00. Grade B.
- **CA-9** Davout arrives on the Goldbach / Telnitz by 08:00 with 6,300–7,000 men. Grade B.
- **CA-10** Allied left and centre collapse to rout between 14:00 and 16:30. Grade A.
- **CA-11** Przybyszewski rearguard fights until about 16:00. Grade B.
- **CA-12** Ice losses at the ponds: contested; accept 2 bodies / 38 guns (lower) to 38–100 guns (upper) [U]. Grade C.
- **CA-13** French total killed 1,200–1,600; wounded 6,000–7,500; Allied total 25,000–38,000; Allied captured 11,000–21,000; Allied guns 160–200. Grade A.
- **CA-14** French win ≥95% of Monte Carlo runs at historical parameters. Grade A.

## 10. Simulation parameters (mapping to `crates/sim/src/scenario.rs`)

### 10.1 Time and weather

- `start: "06:00"`, `duration_h: 11.0` (06:00–17:00), so that first contact is at about T+2 h.
- `weather.sunrise: "07:00"` [K].
- `weather.fog`: a time series of `[hours_from_start, vis_m]`. Use `[[0.0, 150.0], [2.75, 150.0], [3.0, 5000.0]]` so the fog holds until about 08:45 (2.75 h after 06:00) and clears by 09:00 [K from §6.1].
- `weather.fog_below: 300.0`: valley fog below the 324 m Pratzen crest (valley floor not given in sources; 300 m is [K]).
- `weather.temp_c: -3.0` (freezing, frozen ponds) [K].
- `weather.ground_wet: 0.2` (frost on dry ground; no rain recorded) [K].

### 10.2 Sides

- `french`: `retreat_bearing: 270` (retreat west toward Brno) [K].
- `allied`: `retreat_bearing: 90` (retreat east toward Hungary / Hostieradek) [K]; `doctrine.pursuit: "limited"` at the start of the day [K].

### 10.3 Leaders (see §8)

- Napoleon: `skill 0.95`, `initiative 0.5`, `caution 0.4`.
- Soult: `skill 0.7`, `obedience 0.85`.
- Davout: `skill 0.85`.
- Kutuzov: `caution 0.95`, `aggression 0.2`.
- Weyrother: `obedience 0.85`, `initiative 0.2`; **no source confirms the plan's text** [U].

### 10.4 Doctrine

- French line and column infantry: `attack_style: "shock"` for division columns (Pratzen assault), `auto_square: false`.
- Allied infantry: `attack_style: "shock"`, `auto_square: true` [U].
- Guard cavalry (`russian_guard_cav`, `cuirassier`): `pursuit: "limited"`.
- Davout's III Corps: `fatigue: 0.6` on arrival.
- Przybyszewski's rearguard: `ammo: 0.2`.

### 10.5 Orders

- Napoleon's attack order: `OrderKind::Attack`, `Condition::After { time: "09:00" }`, target Pratzen zone.
- IV Corps: `OrderKind::Attack` with `formation: "column"`, `pace: "quick"`.
- Russian Guard counterattack: `OrderKind::Attack`, `formation: "cav_column"` for the Russian Guard horse, `Condition::After { time: "11:30" }`.
- Allied columns: `OrderKind::Move` with `via` waypoints (march from Pratzen-side positions), `Condition::After { time: "06:00" }`.
- Davout: `OrderKind::Move`, `Condition::After { time: "07:30" }`, `fatigue: 0.6`.

### 10.6 Zones

- `pratzen` (key: true): the 324 m plateau.
- `sokolnitz`, `telnitz` (key: true): for CA-8.
- `satschan_ponds`: a water/ice zone for CA-12; the sim needs an ice-breaking event type (not in the schema) [U].

### 10.7 Checkpoint kinds

- `CheckTest::ZoneHeld` for Pratzen by French from 09:00 to 10:00 (CA-4).
- `CheckTest::Contact` for Telnitz from 08:00 (CA-1).
- `CheckTest::Losses` for French and Allied totals (CA-13).
- `CheckTest::ArmyBreaks` for Allied at 16:30 (CA-10).
- `CheckTest::Winner { side: "french" }` (CA-14).
- `CheckTest::NoBreakInFormation` for `square` groups vs cavalry (CA-7); mark grade C.

## 11. Schema gaps (from this review)

1. **Ice breaking.** No event type for a surface (ice) that breaks under artillery and drowns or drops units. The pond losses cannot be expressed without a new zone or event type.
2. **Fog smoke vs valley fog.** `fog_below` covers valley fog; battlefield smoke is not modelled.
3. **Pratzen counterattack timing.** Schema supports `After`; the sources do not agree on a time, so the sim needs a range.
4. **Column-type gap.** The Austerlitz attack columns are battalion columns (`column`, 9 ranks) and the schema's `mass_column` (24 ranks) is for d'Erlon at Waterloo. Check which one the sim should use before setting `formation` per unit.
5. **Gun counts.** Allied guns 278 (napoleon-empire) vs 318 (Wikipedia). The schema takes `count` per battery and has no direct total.

## 12. Scholarly and source disagreements

- **Allied column strength.** 4th column 17,000 (napoleon-empire) vs 23,900 infantry (historyofwar); left wing 30,000 (napoleon-empire) vs 43,000 (Wikipedia). Source needed: Duffy, Goetz.
- **Allied guns.** 278 (napoleon-empire) vs 318 (Wikipedia) [U].
- **Russian Guard counterattack.** Start 11:30 (historyofwar) vs 13:00 (historyofwar, second statement) vs after Napoleon's centre order (frenchempire). Infantry-led (historyofwar: grenadiers broke first line) vs cavalry-led (Wikipedia-derived snippet). Squadron counts: 17 squadrons (popular) vs none verified [U].
- **French Guard response.** Rapp with 2 squadrons Chasseurs + 1 Mameluke (frenchempire) vs 4 + 4 squadrons with horse artillery (Wikipedia-derived snippet) [U].
- **Ice losses.** 20,000 claimed (30th Bulletin) vs "entirely false" (historyofwar) vs "greatly overestimated" (napoleon-empire) vs 38–100+ guns (Wikipedia) [U].
- **French losses.** 1,305 killed (historyofwar); 1,500 killed (napoleon-empire); 1,288–1,537 (Roberts/Sokolov per existing doc); 8,279 total (Roberts per Wikipedia) vs about 9,000 (Wikipedia) [U].
- **Cavalry-into-square.** The Russian cavalry "broke into the French square" (historyofwar) contradicts the sim's square rule [U].
- **d'Erlon mention.** napoleon-empire's page describes a Russian cuirassier charge against "d'Erlon's division" at Austerlitz. d'Erlon's I Corps was not at Austerlitz; this is probably an error in the source [K, flagged].

## 13. Brief claims to verify before use

- "Davout's forced march 110 km in 48 h, then fighting": **supported** [S] Wikipedia, napoleon-empire.
- "Fog until ~08:45": **supported** [S] Wikipedia, frenchempire.
- "Pratzen surprise; Allied columns marching across the front": columns and Kutuzov's turn-back are [S] historyofwar; "marching across the front" is not explicitly stated in fetched sources [U].
- "Russian Guard cavalry charge": **supported in outline** [S] historyofwar, frenchempire; cavalry vs infantry and squadron counts disputed [U].
- "Satschan ponds": **supported**; losses disputed (§6.3, §12).
- "Horses refusing squares" and "cavalry walking/trotting up the slope in mud": not found at Austerlitz [U].
- "Gunners sheltering; guns unspiked": not found [U].
- "Volley counts, ranges and frontages per column": not found in fetched sources; need Duffy/Goetz [U].
