# Waterloo (18 June 1815): unit-level conduct for simulator validation

Companion to `docs/research/battles/waterloo.md` (timeline and strengths). This file covers how units behaved: formations, frontages, fire, skirmishers, artillery, cavalry, troop condition, leaders, phase durations, casualties by phase, checkpoints, and the mapping to `crates/sim/src/scenario.rs` fields.

Tags: **[S]** stated in a fetched source (named below). **[K]** background knowledge, not checked in this pass. **[U]** sources disagree or the figure is unverified. **[D]** derived by arithmetic from a sourced figure.

## 0. Source access and limits (read first)

- Fetched and used: English Wikipedia "Battle of Waterloo" (two sections of the article, offsets 0 and 100000 characters), napoleon-empire.org Waterloo page (the main source for d'Erlon columns, Grand Battery, Ney waves, Guard and Prussian times), napoleonguide.com battle_waterloo2 (partial: Hougoumont, d'Erlon's 1:30 attack, Picton's volley; no unit tables), historyhit.com "How the Battle of Waterloo Unfolded", plus search snippets from warfarehistorynetwork, Britannica (search snippet only; the page returned 403), and popular sites.
- Not accessed: Siborne (*History of the War in France and Belgium*, 1844; *Waterloo Letters*), Adkin (*The Waterloo Companion*), Barbero (*The Battle*), Hofschröer, Muir, Field (*The French Perspective*), Haythornthwaite, Uffindell. The Gutenberg text (pg 58268) and napoleonguide's order-of-battle sub-pages returned 503 or no detail. **Unit-level figures below (battalion counts, squadron counts, frontages per man, gun numbers per battery) are therefore mostly [U] or [K] and must be checked against Siborne and Adkin before they become hard assertions.**
- Caveat on popular sources: historyhit.com contains claims that conflict with Wikipedia and napoleon-empire (for example a "Dutch bayonet charge" and "about 50,000 killed or wounded"). Those are not used here as fact.

## 1. Strengths and their definitions

Use the same figures as `battles/waterloo.md` §2.1, with these additions.

| Item | Figure | Source / tag |
|---|---|---|
| French field army | 72,000–74,500 (infobox vs text) | [S] Wikipedia |
| Anglo-allied field army | 68,000 (infobox) to 74,326 (text) | [S] Wikipedia; [U] |
| Prussians present | ~50,000 in total; not all engaged at once | [S] Wikipedia |
| I Corps (d'Erlon), infantry attacking 13:30 | ~16,000 infantry in 4 divisions (Wikipedia); 17,000 (napoleon-empire.org) | [S]/[U] |
| d'Erlon attack force | "more than 18,000 French bayonets" advancing (napoleon-empire) | [S]; conflicts with 16–17k |
| Ney's cavalry, first wave | ~4,800 sabres (Milhaud's cuirassiers + Lefebvre-Desnoëttes) | [S] Wikipedia |
| Ney's cavalry, full | ~9,000 cavalry in 67 squadrons (Kellermann, Guyot joined) | [S] Wikipedia; napoleon-empire.org gives "10,000 horses" [U] |
| Union Brigade (Royals, Scots Greys, Inniskillings) | 2,651 on paper, ~2,000 in estimates | [S] Wikipedia |
| Hougoumont French force | 33 battalions, ~14,000 (Wikipedia); "more than 10,000" (napoleonguide) | [S]/[U] |
| Hougoumont Allied force | 21 battalions, ~12,000 (Wikipedia); "2,000 British Guardsmen" (napoleonguide) | [S]/[U]. The 2,000 figure appears to count only the Guards companies |
| La Haye Sainte garrison | 400 KGL light infantry (Wikipedia); napoleon-empire.org's "42 survivors" is an internal claim | [S]/[U] |
| Middle Guard attack | five battalions (Wikipedia) vs "nine battalions, not more than 6,000" (napoleon-empire.org) | [U] |

## 2. Formation and frontage by corps / division / brigade

Frontage per man is not given in any fetched source. Values below are [K] standard figures: about 0.6 m per file in line (roughly 2 ft per man, shoulder to shoulder) and about 0.4 m per file in close column. Cavalry: about 2.5 m per horse in line. Use them only as starting values.

### 2.1 French I Corps (Comte d'Erlon)

| Division | Commander | Notes |
|---|---|---|
| 1st (Quiot) | d'Erlon's corps; division commander Quiot | Deployed two brigades side by side toward La Haye Sainte [S] Wikipedia. Skirmished rather than attacked [S] napoleon-empire.org |
| 2nd (Donzelot) | Donzelot | Deep column; reported "totally disorganized" by napoleon-empire.org [S] |
| 3rd (Marcognet) | Marcognet | Deep column; "totally disorganized" [S] napoleon-empire.org |
| 4th (Durutte) | Durutte | Only skirmished, on Smohain / Haye-Sainte [S] napoleon-empire.org |

- **Formation.** Wikipedia: "Three divisions were in deep columns, 8–9 battalions each, with five paces between battalions" [S]. napoleon-empire.org: "The battalions were lined up one behind another in compact masses, 180 men wide by 24" [S]. The brief's 200-by-24-to-27 figure is therefore not confirmed; the nearest sourced value is **180 files × 24 ranks**. Treat 180×24 as the primary target with a range of 180–200 files and 24–27 ranks. [U]
- **Simulator mapping.** `formation: "mass_column"` (24 ranks, rank_d 1.0). Use `ranks: 24` and a file count per element chosen so the front is about 180 men. Pick `men` per element so that battalions of about 600–800 men fit the 8–9 battalion column [K].
- **Frontage (derived, [D]).** 180 files × ~0.4 m per file (close column) ≈ 70–75 m. Depth: 24 ranks × ~0.9–1.0 m ≈ 22–24 m, plus the 5-pace gaps between battalions [K]. Wikipedia's "roughly 14,000 men over about 1,000 m" gives a *spread* across the attack, not a column width [S/U].
- **Pace.** Advance across ploughed or wet ground at column pace. Pace field: "walk" for the mass column, to reflect the mud [K].

### 2.2 Allied right of the attack (Picton's 5th Division and Dutch-Belgians)

- **Dutch-Belgian front line.** Bylandt's brigade of the 2nd Netherlands Division, flanked by Kempt's and Pack's British brigades [S] Wikipedia. Picton's second line (British and Hanoverian) lay behind the ridge [S] Wikipedia.
- **Brigades.** Kempt, Pack, Robinson are named as the 5th Division's brigades in [S] napoleonguide and popular sources. Battalion composition of each brigade was not verified [U]. Adkin and Siborne would settle this.
- **Formation.** British line of two ranks (line2 in the schema); Picton's men lay or stood behind the reverse slope before rising [S] historyhit, napoleon-empire.
- **Simulator mapping.** `formation: "line2"` for British line; `line3` only for Hanoverian/Dutch-Belgian lines if the sim needs the three-rank counterpart (the `allied_line` type's default is `line3`, which is the Allied continental default in the library; British should be `br_line` with `line2`).

### 2.3 Allied reserve and heavy cavalry

- **Union Brigade** (Royals, Scots Greys, Inniskillings) under Ponsonby, with **Household Brigade** under Somerset, both under Uxbridge [S] Wikipedia.
- Schema: `br_heavy_cav` (default `cav_line`, column alternative `cav_column`). Squadron counts were not verified [U].

### 2.4 French cavalry

- **Milhaud's cuirassiers**, **Lefebvre-Desnoëttes' light cavalry**, **Kellermann's** and **Guyot's** heavy cavalry (Guard, from 17:00 per napoleon-empire.org) [S] Wikipedia / napoleon-empire.org.
- Schema: `cuirassier` (default `cav_column`, alternative `cav_line`), `light_cav` / `lancer`. Ney's attacks were in mass; the sim should represent them as deep `cav_column` with 8 ranks [K].

### 2.5 Other French and Allied units named in sources

- **VI Corps (Lobau)**, held in reserve, deployed against the Prussians at Plancenoit. Young Guard divisions under Duhesme, plus two regiments of Old Guard grenadiers and foot chasseurs under Morand and Pelet [S] napoleon-empire.org.
- **Imperial Guard.** Middle Guard attack under Ney, about 19:30 [S].
- **Grand Battery** (see §4.1).
- **Dutch and Belgian skirmishers** and **Kempt's** and **Pack's** skirmish lines occupy the crest forward of the reverse slope in the Grand Battery's targeting [S] Wikipedia.

### 2.6 Squares

- No square count or frontage per square is given in fetched sources [U]. Standard square of four ranks (the schema's `square` formation, all-round) is [K].
- Sources record squares being formed by the British infantry against Ney's cavalry [S] Britannica snippet, napoleon-empire.org, Wikipedia.

## 3. Fire conduct

### 3.1 Infantry volleys and charges

- **Picton's division at d'Erlon's attack.** Multiple popular sources and napoleonguide say the 5th Division stood up and fired "a devastating volley" into the deploying French column, then Picton ordered a bayonet charge. He was killed while leading it [S] napoleon-empire, Kempt-brigade eyewitness account in the Warfare History Network search result [S, secondary].
- **Number of volleys.** One volley is the sources' common count for Picton's own division [S, popular]. No source fetched says two or more volleys [U].
- **Pack's brigade.** Wikipedia says Pack's regiments "faltered and fired instead of charging" [S]. This conflicts with a clean volley-and-charge across the whole division. The brief's statement that "Picton's brigade fired one volley then charged d'Erlon" is supported for Picton's own brigade(s) but **not confirmed for Pack's**. [U]
- **Dispatch.** Wellington's dispatch: Picton "fell gloriously leading his division to a charge with bayonets, by which one of the most serious attacks made by the enemy on our position was repulsed" [S] quoted by napoleon-empire and the search snippet.
- **Simulator mapping.** `attack_style: "fire_then_charge"`, `volleys_before_charge: 1`, `fire_range` ~ 150 m (see §4.3 on the range that opened fire on columns) [K for the range]. For Pack, use `attack_style: "fire"` with a charge order only if the sim is set to test the Wikipedia variant.

### 3.2 Range at which fire opened

- No fetched source gives the range at which Picton's line first fired on d'Erlon's columns [U]. Wikipedia's reverse-slope description implies the British waited behind the crest until the French were close, so 100–150 m is a reasonable [K] starting range, consistent with `line` fire at close range. Adkin and Siborne would settle this.
- The Dutch-Belgian skirmishers (Perponcher's 2nd Dutch division and Kempt / Pack skirmishers) engaged first [S] Wikipedia.

### 3.3 Skirmisher screens

- **French.** Sources name no tirailleur density for d'Erlon [U]. The 1st and 4th divisions "only skirmished" rather than attacking [S] napoleon-empire.org. Schema: `skirmish` formation with `skirmish` attack style for the 1st and 4th divisions [K].
- **Allied.** Dutch-Belgian and British skirmishers on the forward slope were the Grand Battery's targets [S] Wikipedia. Kempt's brigade contained light/rifle elements (95th) [K].
- **95th Rifles.** Napoleonguide notes a detachment of 95th riflemen forced from a gravel pit near La Haye Sainte [S] napoleonguide.com (battle_waterloo2 fetch). The 95th's skirmish density is not given [U].

### 3.4 Musketry effects on columns

- The Dutch-Belgian and British lines in Wikipedia's d'Erlon narrative "forced the Anglo-allied line back", with Pack's regiments failing to charge [S]. The net effect was the French column pushed back on the ridge. Effect on casualties is not given [U].

## 4. Artillery

### 4.1 Grand Battery

- **Guns.** 80 guns (Wikipedia [S]; napoleon-empire "80 (or 78)" [S]; the sum of the Grand Battery in the infobox is not separately given [U]). Napoleon's total guns on the field are 246–254 (per `battles/waterloo.md`).
- **Position.** Described as covering "1,400 metres facing the Anglo-Dutch centre" [S] napoleon-empire. Sources also say the battery was too far back to aim accurately [S] Wikipedia.
- **Opening time.** Lord Hill gives 11:50 [S] Wikipedia, one source gives 11:30 [S] historyhit, and napoleon-empire.org has "about half an hour of preparation from roughly 12:30–1 p.m." [S] with a second preparation 15:00–16:00 [S]. The Brown timeline gives 11:50 to 13:30 [S per existing doc]. **The sim must accept 11:30–13:30.** [U]
- **Targets.** Skirmishers of Kempt, Pack and Perponcher's 2nd Dutch division [S] Wikipedia. Most shot landed on the reverse slope and bounced/skidded over the crest [S] Wikipedia and napoleon-empire. Wikipedia reports the bombardment forced the Union Brigade to move left to reduce casualties [S].
- **Effect.** Napoleon-empire: "ineffective because the enemy was hidden behind the ridge and the muddy ground stopped ricochets" [S]. This supports the reverse-slope and mud penalties in `tuning`.
- **Schema mapping.** Use unit type `foot_art_12` (roundshot_12) or `foot_art_9`, count 80 across battery groups of about 8 guns, `formation: "battery"`, `attack_style` `fire`, `order kind: "bombard"`. The schema has no field for "fire over the crest"; use `Bombard` at the crest and rely on the reverse_slope doctrine on the target side [K].

### 4.2 Roundshot against men lying down

- Sources record that the British lay down behind the crest and the roundshot largely overshot or skipped [S] Wikipedia, napoleon-empire. Quantitative effect is not given [U].
- Mud reduced bounce: napoleon-empire says "the muddy ground stopped ricochets" [S].

### 4.3 Canister at squares

- Canister at short range against squares after La Haye Sainte fell [S] Wikipedia ("French artillery then fired canister at the squares at short range").
- Schema: `canister_12` weapon. Use at the La Haye Sainte phase only.

### 4.4 Horse artillery and cavalry support

- Ney's cavalry waves had **no horse artillery or infantry support** [S] Wikipedia ("No horse artillery or infantry supported it"); napoleon-empire.org says the French cavalry "neglected to have it backed up by the artillery" [S].
- Schema: `horse_art` (battery, `limbered` alternate) with no attached cavalry order for the Ney phase, to reproduce the historical absence.

### 4.5 Gunners sheltering in squares and guns left unspiked

- Not found in any fetched source [U]. This is an unverified claim from the brief.
- Sim status: no schema field for gun spiking or limbering under cavalry threat. Use `Withdraw`/`LeaveField` on guns only if a source is found. Flag as a schema gap (§8).

### 4.6 Ammunition

- La Haye Sainte's riflemen exhausted their ammunition before the farm fell [S] Wikipedia; the KGL garrison of 400 ran out. Schema: `ammo` multiplier on KGL unit group, set low (for example 0.1–0.2) [K].
- No ammunition figure is given for the Grand Battery [U].

## 5. Cavalry conduct

### 5.1 Union Brigade and Household Brigade (~14:00–15:00 window)

- **Sequence.** After d'Erlon's attack was broken, Ponsonby's Union Brigade and Somerset's Household Brigade charged with Uxbridge leading. The Household Brigade routed the cuirassiers guarding d'Erlon's flank. The Union Brigade broke infantry lines and captured the eagles of the 105e and 45e Ligne [S] Wikipedia; napoleon-empire says "many prisoners and an eagle" [S] (its dispatch quotes).
- **Pursuit out of control.** Napoleon-empire: "they charged too far, were counterattacked by Milhaud's cuirassiers and the 4th Lancers, and Wellington 'had no more cavalry'" [S]. Britannica snippet says the Union Brigade ignored Uxbridge's recall order [S, search snippet]. This supports the brief's "pursuit out of control".
- **Destruction.** Ponsonby captured and killed, by a lancer thrust or by Jacquinot's men [U]; the sources disagree on the killer (Wikipedia: a lancer; a search snippet: Jacquinot's men). Counter-charge by Milhaud's cuirassiers and Jacquinot's lancers drove the Union Brigade off the valley [S] Wikipedia.
- **Losses.** Official: 1,205 troopers and 1,303 horses [S] Wikipedia. Another source: about 600 dead and wounded out of about 1,000 [S] search snippet (conflicting). The 2,500 figure in Britannica's snippet (a third of those taking part) conflicts with both [U].
- **Schema.** `br_heavy_cav` for the Union Brigade with `pursuit: "free"` (Uxbridge's order to recall was ignored) and `aggression` high for Ponsonby. The Household Brigade (`br_heavy_cav`) under Somerset with `pursuit: "limited"`.

### 5.2 Ney's cavalry attacks against squares

- **Sequence and count.** Wikipedia: first attack "a little before 16:00" with ~4,800 sabres; later waves (Kellermann and Guyot) joined to total ~9,000 in 67 squadrons; British witnesses recorded 12 assaults [S]. Napoleonguide: first wave about 16:00 (Milhaud, Delort, Lefebvre-Desnoëttes); second wave at 17:00 with Kellermann and Guyot; "attacked again and again twelve times"; by about 17:30 "the French cavalry was almost destroyed", leaving 800 carabiniers [S]. Historyhit: "about 9,000 cavalry… sent against the allied centre" around 16:00 [S, popular]. The brief's 12 is supported; the timing is 16:00–17:30 [U].
- **Squares.** Allied infantry formed square against each wave; no square broken by cavalry alone [S] Wikipedia (the existing doc's checkpoint 15 and 34). Historyhit: "cavalry charged in successive waves, and the line held" [S popular].
- **Support.** No horse artillery and no infantry support in the first phase [S] (see §4.4). The later combined assault by Bachelu's division and Tissot's regiment (about 6,500 infantry) was halted by the Household Brigade [S] Wikipedia.
- **Horses refusing squares.** Not in any fetched source [U]. Schema has `formation.refuse` parameter (per `crates/sim/src/data.rs` horse-refusal field, scale 0–1, "how strongly a STEADY unit in this formation makes horses refuse"). Set for square = high [K].
- **Walking or trotting up the slope in mud.** Not stated in fetched sources [U]; the mud and uphill were noted by Mud and slope accounts in search snippets [S popular]. Use `pace: "walk"` for the approach and a mud penalty [K].
- **Ney's leadership.** Ney led the attacks personally and "believed he saw an allied withdrawal" [S historyhit, popular]. Napoleon said the cavalry was "an hour too soon" [S] Wikipedia.

### 5.3 Prussian cavalry

- No sourced unit-level detail in this pass [U].

## 6. Troop condition

### 6.1 Night of 17–18 June

- **Rain.** Overnight rain made the ground soaked and sodden [S] Wikipedia ("the battle was delayed by sodden ground"); popular sources describe a heavy night storm, the men sleeping in open ground, and a "frozen wind" from the east [S popular, search snippets]. The existing timeline doc calls this [K]. **No fetched source gives a rainfall figure or a duration.** [U]
- **Sleep and food.** Men slept in the open in wet clothing [S search snippets]. No ration or sleep figure is given [U].
- **Movement to the field.** The French "were forced to march through rain and black coal-dust mud to reach Waterloo" [S] historyhit (Armies section).
- **Prussians.** Bülow's last troops left Wavre at 10:00, six hours after the leading elements [S] Wikipedia. Roads were in poor condition after the night's rain [S] Wikipedia.
- **Guns in mud.** Heavy French guns "sank so deeply into the mud" that they could not be used at first; the battle could not start until the ground dried [S search snippets]. This supports the delayed Grand Battery start and a wet-ground penalty.

### 6.2 Schema settings for troop condition

- `weather.rain`: high from 0 to about 4 h (overnight rain ended by the morning, per historyhit "the storms had passed") [S/K]; `ground_wet` 0.8 (existing doc).
- `rest` for French: 0.3 (marched and slept wet, no hot meal) [K]. For Allied: 0.4 [K]. Prussians: 0.2 (marched from Wavre) [K].
- `fatigue` for Prussian corps arriving at 16:30: 0.5 [K].

## 7. Leaders

Each entry: what the sources report; the schema values suggested are [K] for calibration.

| Leader | Sourced behaviour | Suggested schema (K) |
|---|---|---|
| **Napoleon** | Judged Ney's first cavalry attack an hour too soon [S] Wikipedia. Delayed the battle for drying ground [S] snippets. Sent the Guard forward at ~19:30 [S] Wikipedia. Mud reportedly made him fear for cavalry horses [S popular]. | skill 0.9, aggression 0.7, initiative 0.4, caution 0.5, charisma 0.9, obedience 0.8 |
| **Ney** | Led the cavalry attacks and the Middle Guard attack personally [S] Wikipedia/napoleon-empire.org; "attacked again and again twelve times" [S] napoleon-empire.org; believed Allies withdrawing [S] historyhit. Led from the front [S] Wikipedia implicitly. | skill 0.55, aggression 0.95, initiative 0.85, caution 0.1, charisma 0.85, obedience 0.35, courage 0.95, leads_from_front true |
| **Wellington** | Reverse-slope deployment of most infantry [S] Wikipedia; ordered the Union cavalry's recall apparently ignored by Ponsonby (Uxbridge's order) [S snippet]; "Night or the Prussians must come" [S historyhit, quotation unverified in primary]. | skill 0.9, aggression 0.3, initiative 0.4, caution 0.8, charisma 0.8, obedience 0.9, courage 0.7 |
| **Blücher** | Not directly in the fetched narrative. Prussian arrival times depend on Bülow and Zieten [S] Wikipedia. | skill 0.7, aggression 0.9, initiative 0.8, caution 0.3, charisma 0.8, obedience 0.6 [K] |
| **Picton** | Killed leading the bayonet charge [S] Wikipedia / dispatch. Stood the division up behind the crest to fire [S] napoleonguide. Killing time not given [U]. | skill 0.8, aggression 0.8, initiative 0.7, caution 0.3, charisma 0.85, obedience 0.6, courage 0.9, leads_from_front true, successor "Kempt" [S: Kempt took command] |
| **d'Erlon** | Commanded I Corps; his four divisions attacked in deep columns [S]. Sources do not give personality. The 2nd and 3rd divisions were disorganised [S] napoleon-empire.org. | skill 0.6, aggression 0.6, initiative 0.4, caution 0.4, charisma 0.6, obedience 0.8 [K] |
| **Uxbridge** | "Carte blanche" from Wellington to commit cavalry at discretion [S] historyhit; Ponsonby ignored recall [S snippet]; "Wellington had no more cavalry" [S napoleon-empire]. | skill 0.7, aggression 0.8, initiative 0.7, caution 0.4, charisma 0.8, obedience 0.6 [K] |
| **Ponsonby** | Led the Union Brigade beyond control; captured and killed [S/U]. | aggression 0.85, initiative 0.4, obedience 0.4, courage 0.85 [K] |
| **Soult / Grouchy / Lobau** | Grouchy's absence at Wavre [S] Wikipedia context. Lobau held the VI Corps against Bülow [S]. | Lobau skill 0.75 [K] |

## 8. Phase durations, casualties and per-phase checkpoints

### 8.1 Phases (sim time with 06:00 as t=0, from `battles/waterloo.md` §4)

| Phase | Window (historical) | Duration | Source status |
|---|---|---|---|
| Hougoumont opening | 10:00–11:30 | up to 90 min | [U] |
| Grand Battery bombardment | 11:30–13:30 | ~1.5–2 h before d'Erlon | [U] |
| d'Erlon's attack and repulse | 13:30–~14:30 | ~1 h | [S]/[K] |
| Union Brigade charge | ~14:00–15:00 | ~30–60 min | [U] |
| Ney's cavalry waves | ~16:00–17:30 | ~1.5 h | [S] napoleon-empire.org, [U] Wikipedia |
| La Haye Sainte falls | ~17:30–18:30 | | [S]/[U] |
| Prussian pressure on Plancenoit | 16:30–20:00 | ~3 h | [S] |
| Middle Guard attack and rout | ~19:30–20:30 | ~30–60 min | [S] |
| Allied advance | ~20:00–21:00 | | [S] |

### 8.2 Casualties by phase and cause

- **Overall.** Anglo-allied 15,000–20,000 (Wikipedia: Wellington's army killed 3,500, wounded 10,200, missing 3,300, total 17,000) [S]. Napoleon-empire gives "29,500" Allied losses, which conflicts with its own breakdown summing to 26,100 [U]. Prussians 6,604–7,000 [S]. French killed and wounded 24,000–27,000 [S]; French captured about 8,000, deserted about 15,000 [S] Wikipedia.
- **By phase.** No fetched source gives casualties by phase. Hougoumont losses: 685 Nassau killed [S] (footnote, Hougoumont page via existing doc). Union Brigade: 1,205 troopers and 1,303 horses [S]. Horses: at least 7,000 dead or wounded (both sides) [S]. Phase-level values must be taken from Siborne or Barbero [U].
- **Cause.** Canister at close range against squares, and musketry against the cavalry, are the cited causes of the square losses [S] Wikipedia/napoleon-empire.org. Artillery at Hougoumont was the main cause of building fires [S] Wikipedia.

### 8.3 Checkpoints (grade per `battles/waterloo.md` §7; tolerance in brackets)

- **CW-1** Picton killed in d'Erlon's attack between 13:30 and 14:30 [±30 min]. Grade C.
- **CW-2** d'Erlon's first attack begins no earlier than 13:00 and reaches the Allied line by 13:30 [±15 min]. Grade B.
- **CW-3** I Corps formation: frontage 180 files (range 180–200), depth 24 ranks (range 24–27). Grade C; these are the sources' two values.
- **CW-4** Picton's division fires one volley before its bayonet charge; Pack's brigade does not charge [U, grade C]. The sim should accept either outcome and report which occurred.
- **CW-5** Grand Battery opens between 11:30 and 13:30 with 80 guns [±60 min]. Grade B.
- **CW-6** Union Brigade charge begins 14:00–15:00; Scots Greys capture an eagle [grade B]; Ponsonby killed [grade B].
- **CW-7** Ney's first cavalry attack begins 15:30–16:00 with about 4,800 sabres; total about 9,000 in 67 squadrons by 17:00 [±30 min]. Grade B.
- **CW-8** Allied infantry in square against each cavalry wave; no square broken by cavalry alone (`NoBreakInFormation` for the Allied square groups) [grade A].
- **CW-9** Ney's waves number 12 or more [grade B; sources cite "twelve"].
- **CW-10** La Haye Sainte falls between 17:30 and 18:30 after its ammunition runs out [grade A].
- **CW-11** Prussians reach Plancenoit (Bülow attacks Lobau) between 16:30 and 17:00 [±30 min]. Grade B.
- **CW-12** Zieten's I Corps engages between 18:00 and 19:30 [grade C; sources differ].
- **CW-13** Middle Guard attack begins about 19:30 and is repulsed by Maitland's Foot Guards and Chassé's Dutch [grade B].
- **CW-14** French army routs after 20:00 [grade A].
- **CW-15** Allied total killed and wounded 15,000–20,000; Prussian 6,000–7,500; French killed and wounded 24,000–30,000 [grade A/B].

## 9. Simulation parameters (mapping to `crates/sim/src/scenario.rs`)

### 9.1 Weather and time

- `start: "06:00"`, `duration_h: 15.0` (06:00–21:00) [K].
- `weather.rain`: `[[0.0, 0.0]]` after the overnight rain; mud from the start: `ground_wet: 0.8`. Use `rain` only if the night storm must be modelled (`[[0.0, 0.8], [2.0, 0.0]]`) [K].
- `weather.sunrise`: "04:00" (about 04:00–04:50 local, [K]).
- `weather.fog`: none; battlefield smoke is not in the schema, so use `fog` only if a visibility-on-smoke test is needed [K].
- `temp_c`: 16 [K].

### 9.2 Sides

- `french`: `retreat_bearing: 180` (retreat south toward Genappe) [K]. `doctrine.attack_style` default `shock`, `auto_square: false`.
- `allied`: `retreat_bearing: 0` (north, toward Brussels) [K]. `doctrine.auto_square: true` (British and Hanoverian infantry formed square on cavalry threat) [S].

### 9.3 Leader parameters

See §7. Suggested:
- Napoleon: `skill 0.9`, `initiative 0.4`.
- Ney: `aggression 0.95`, `caution 0.1`, `leads_from_front: true`, `obedience 0.35`.
- Wellington: `caution 0.8`, `aggression 0.3`, `obedience 0.9`.
- Picton: `leads_from_front: true`, `successor: "Kempt"`.
- Uxbridge: `obedience 0.6`; Ponsonby: `obedience 0.4`, `aggression 0.85`.

### 9.4 Doctrine

- British line (`br_line`, `line2`): `attack_style: "fire_then_charge"`, `volleys_before_charge: 1`, `reverse_slope: true`, `auto_square: true`, `fire_range: 150`.
- Dutch-Belgian and Hanoverian: `attack_style: "fire"`, `reverse_slope: true`.
- d'Erlon columns (`mass_column`): `attack_style: "shock"`, `reverse_slope: false`.
- Union and Household cavalry (`br_heavy_cav`): `pursuit: "free"` for Union; `pursuit: "limited"` for Household.
- Ney's cavalry (`cuirassier`, `light_cav`): `attack_style: "shock"`, `pursuit: "free"`.
- Grand Battery (`foot_art_12`): `attack_style: "fire"`. The "1,400 metres" in napoleon-empire is the battery's **frontage**, not a fire range; the fire range for roundshot is not given in sources [U], so set it from the roundshot weapon's range in `data.rs` [K].

### 9.5 Orders

- `OrderKind::Bombard` for the Grand Battery at 11:50, target = Allied skirmisher line [S].
- `OrderKind::Attack` with `formation: "mass_column"` for d'Erlon at 13:00 (`after`), with `pace: "walk"` [K].
- `OrderKind::Attack` with `formation: "cav_column"` for each Ney wave, `discretionary: false`.
- `OrderKind::Hold` with `formation: "square"` for Allied infantry at La Haye Sainte and Mont-Saint-Jean.

### 9.6 Units

- `mass_column` for I Corps: `men` per element and `ranks: 24`; `count` = number of columns.
- `br_line`: `formation: "line2"`, `experience` high, `rest: 0.4`.
- `foot_art_12` and `horse_art`: `ammo` multiplier for the Grand Battery (no source value) [K].
- KGL at La Haye Sainte: `ammo: 0.15` [K].

### 9.7 Conditions and checkpoints

- `Condition::After { time: "13:00" }` for d'Erlon.
- `Condition::LeaderLost { command: "picton" }` for the checkpoint CW-1.
- `Condition::Routed` for the French army at 20:00 (CW-14).
- `CheckTest::Routs`, `CheckTest::Contact`, `CheckTest::NoBreakInFormation`, `CheckTest::Losses` for CW-8 and CW-15.

## 10. Schema gaps the sim cannot express (from this review)

1. **Gun spiking and limbering under cavalry threat.** No field. Needed for the "gunners shelter in squares" claim (§4.5), though that claim is itself unverified.
2. **Battery-level gun count.** Unit groups are counted as elements of `men`; a 12-gun battery needs `count` and `men` with the right per-element meaning [K].
3. **Smoke as visibility.** `fog` is a time series but not smoke; Waterloo smoke needs `fog` or a new field.
4. **Squadron count per cavalry unit.** The schema uses `men` per element; a squadron count is implicit.
5. **Horse refusal.** Exists in `formation` data (per `data.rs`) but is not a scenario field.

## 11. Scholarly disagreements to resolve

- Picton's d'Erlon volley: one volley (Kempt account, napoleon-empire) vs Pack's brigade faltering and firing without charging (Wikipedia). Source: Siborne; Adkin.
- d'Erlon's column width: 180 (napoleon-empire.org) vs 200 (brief) [U].
- Grand Battery opening: 11:30 (historyhit), 11:50 (Hill via Wikipedia), 12:30 to 13:00 (napoleon-empire.org preparation). Source: Adkin; Brown timeline.
- Ney's first cavalry attack: 16:00 (Wikipedia) vs 17:00 (napoleon-empire.org second wave).
- Middle Guard: five battalions (Wikipedia) vs nine battalions, not more than 6,000 (napoleon-empire.org).
- Zieten's engagement: 18:00 (Wikipedia) vs about 19:00 (napoleon-empire.org).
- Ponsonby's killer: lancer (Wikipedia) vs Jacquinot's men capturing him (search snippet).
- Union Brigade losses: 1,205 troopers and 1,303 horses (Wikipedia) vs about 600 dead and wounded out of 1,000 (search snippet).
- Allied losses: 26,100 (napoleon-empire breakdown) vs 29,500 (its stated total).
- Hougoumont defenders: 2,000 Guards (napoleonguide) vs 12,000 Allied (Wikipedia). Likely the napoleonguide figure counts only the British Guards companies.

## 12. Unverified items from the brief, to check before use

- "Picton's brigade fired one volley then charged d'Erlon": supported for Picton's own division; not confirmed for Pack's (see §11).
- "Ney's mass cavalry attacks against squares (no infantry/horse artillery support)": supported [S].
- "Horses refusing squares": not found in any fetched source [U].
- "Cavalry walking up the slope in mud": not found as a specific statement [U].
- "Gunners sheltering in squares; guns left unspiked": not found [U].
- "Rain the night before": supported qualitatively [S]; no duration or rainfall figure [U].
- "Prussian march from Wavre": Bülow left at 10:00 [S] Wikipedia; march distance not given in fetched text [U].
