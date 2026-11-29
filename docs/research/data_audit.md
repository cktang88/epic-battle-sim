# Data audit: physical parameters in crates/sim/data

Date: 2026-11-29. Scope: every weapon, formation and unit type in `common.json`, `ancient.json`, `medieval.json`, `napoleonic.json`, `acw.json`, plus the code paths in `crates/sim/src/combat.rs` that consume them (`compute_fire`, `apply_hit`, `casualties`). No code or JSON was edited.

## Status legend

- **OK**: matches a historical figure I checked, within the range the sources allow.
- **CHECK**: plausible, but the value is outside a cited range, or conflicts with the project's own research docs.
- **WRONG**: contradicts a checked source, or the code uses the field in a way that contradicts its own documentation.
- **UNVERIFIED**: no source checked in this pass. Not evidence that the value is wrong.

Confidence in the sources is noted per row. Most of the secondary sources found were blogs, forums and reenactment sites. Primary texts (Hughes *Firepower*, Muir, Haythornthwaite, Duffy, Strickland & Hardy, Polybius, Vegetius, the 1792 and 1807 British regulations, the 1791 French Règlement) were **not reached** in this pass. Where a row says a primary text is needed, that is the gap.

## Most important wrong or doubtful values (summary)

1. **`canister_12` pellets = 100** (`napoleonic.json`). The only checked figure for a 12-pdr canister is **27 balls** (M1841 / M1857 Napoleon, Wikipedia and HistoryNet collector article). With 100 pellets the model yields about 3.2 casualties per round at 100 m, against about 0.85 with 27. The `foot_art_9` battery also uses this round. Fix the count first, then re-derive `p_hit` (the research doc's 2-5 casualties per round at 100-200 m is itself low confidence).
2. **Rain misfire is applied wrongly** (`combat.rs` line 125 and 189). `wet = self.env.rain` is the raw, unclamped, unit-less weather input, and it is **added** to the base misfire: `misfire = w.misfire + w.rain_misfire * wet`. For a musket at `rain = 1.0` this gives 0.15 + 0.55 = **70% misfire** (rate floor 0.05). The field doc in `data.rs` says "fraction of shots lost ... (flintlock ~0.5)", and the research doc says "multiplier on base misfire (1.5-2.5x)". Neither matches the code. The rain input's unit is not documented anywhere I found.
3. **`rain_misfire` on bows** (`indian_longbow`, 0.5). A bow does not misfire. Rain affects bowstrings and accuracy, not ignition. The research doc suggests x0.9 accuracy for longbows in rain. This is a category error.
4. **Longbow sustained rate of fire 8/min and ammo 72.** Sources checked: about 10 aimed/min in burst (Strickland & Hardy as quoted by others), 5-6/min sustained (Tastes of History; Simon Stanley would not exceed 6/min with the heaviest bows). Sheaf = 24 arrows; the research doc's campaign range is 24-60. Recommend about 6/min sustained, 10/min burst, and 24-48 arrows.
5. **Firearm and longbow lethality disagree with the project's own research.** `musket` lethality is 0.95 and `long_rifle`, `rifle_musket`, `breech_carbine` are 0.95. The research doc (`missile_and_firearms.md` section 6) gives 0.3 per hit for smoothbore and rifle-musket. The longbow is 0.55 in data versus 0.15 unarmoured in the research doc. The ACW anecdote (one hit per roughly 400 rifle shots) implies about 0.25% casualties per shot. The repo gives about 4.7% at 100 m. These are not the same quantity, but the gap is about an order of magnitude and needs a decision.
6. **Movement speeds and their labels.** `walk` for French line is 1.25 m/s. The 1791 Règlement ordinary step is 76 paces/min at 2 pieds (about 0.76 m), which is about **0.96 m/s**. The accelerated step (100/min) is about 1.27 m/s, and the 1807 British quick step (108/min) is about 1.37 m/s. So `walk` is really a battle advance, not the ordinary march. The research doc's "0.6-0.7 m/s at 75 paces/min" is an arithmetic error (75 x 0.76 = 57 m/min = 0.95 m/s).
7. **Sling range 140 m** is short against the research range of 150-250 m effective, with secondary claims of 300-400 m maximum. Low confidence, but probably under-ranged.
8. **Skirmish frontage** `file_w = 3.0` conflicts with the research doc's own table, which gives 1.5-2.0 m per skirmisher in section 10 and 3-6 m in the master table. Internal inconsistency to resolve.
9. **Manipular depth** `ranks = 8` against the research's 10-12 rank reconstruction of a 120-man maniple (estimate). Medium confidence, depends on the Polybius reading.
10. **Run speeds** for infantry (2.5-3.5 m/s) exceed the research doc's estimates for hoplites (1.5-2.5 m/s final run) and Roman closing (1.5-2 m/s). Probably acceptable as short sprints, not as sustained formed movement.
11. **Foot artillery crew and canister mapping**: `foot_art_9` (a 9-pdr) uses 12-pdr canister. The ACW battery has `crew_per_gun = 20` while its weapons carry `crew = 9`. Only `crew_per_gun` is read by `weapon_count`, so the weapon-level `crew` field is dead data.

---

## Table 1: Weapons (firearms, artillery, bows, thrown)

Columns: item | field | current value | historical value/range | source | recommendation

### Smoothbore musket (napoleonic `musket`)

| Item | Field | Current | Historical value/range | Source | Recommendation |
|---|---|---|---|---|---|
| musket | rof | 2.0 /min | Actual battle rate 2-3/min; optimum drill 4-5/min. **OK** at the low end. | [historyofwar, Brown Bess](https://www.historyofwar.org/articles/weapons_brown_bess.html) (fetched) | Keep 2.0. The engine multiplies by drill and condition, so the effective rate is already below this. |
| musket | misfire (dry) | 0.15 | 1834 British trials: about 1 in 6.5 flintlock shots (about 15%), percussion about 1 in 166. Reported secondhand on forums. historyofwar gives 20-40% with no source. | [CivilWarTalk, misfire rate](https://civilwartalk.com/threads/misfire-rate.222197/); historyofwar (fetched) | **CHECK.** 0.15 is defensible against the only quantitative figure. Find the 1834 trial report. |
| musket | rain_misfire | 0.55 (additive, raw rain) | Research doc: a multiplier of 1.5-2.5 on the base misfire, unverified. No checked source on rain misfire. | `missile_and_firearms.md` section 2.3 | **WRONG as implemented** (see summary item 2). Replace with clamped wetness `w in 0..1`, and make it multiplicative on base misfire: `misfire = base * (1 + k * wet)`, k about 1.5. Document the unit of `env.rain`. |
| musket | p_hit [0, 50, 100, 150, 200, 250 m] | 0.12, 0.07, 0.035, 0.018, 0.008, 0.002 | Trial figures (secondhand, unsourced to a primary Prussian report): about 60% at 75 yd, 40% at 150 yd, 25% at 225 yd, against a battalion target. These are trial values. Battle hit rates are widely quoted as a few percent but not traced to a primary source. Repo values are about 1/10 to 1/25 of trial at 69-206 m. | [Armchair General](https://the-armchair-general.blogspot.com/2022/04/modeling-accuracy-of-napoleonic-musketry.html), cited in `missile_and_firearms.md`; [Hughes, Firepower](https://historynet.com/book-review-firepower-weapons-effectiveness-on-the-battlefield-16301850-major-general-bp-hughes-mh/) (not accessed) | **UNVERIFIED** as battle values. Hughes's tables are the decisive source and were not reached. Do not change until then. |
| musket | lethality | 0.95 | Research doc: 0.3 per hit (estimate). | `missile_and_firearms.md` section 6 | **CHECK / likely WRONG vs project research.** At 50 m the repo gives 0.07 x 0.95 = 0.067 casualties/shot. The research's battle factor range (0.1-0.3) with 0.3 lethality gives roughly 0.005-0.05. Decide which is intended and document it. |
| musket | range | 250 m | Effective 75-150 yd (about 70-135 m); max about 250 yd (about 230 m). | historyofwar (fetched) | **OK** as a maximum. |
| musket | ammo | 60 | 60 rounds per man is the commonly cited pouch load. | `missile_and_firearms.md` section 2.1 (marked [M]) | **UNVERIFIED** but plausible. |
| musket | first_volley | 2.0 | No source. A loaded first volley is plausible. | none | **UNVERIFIED.** |
| musket | suppression 0.6, smoke 1.0 | | No source. | none | **UNVERIFIED** (not physical in the usual sense). |

### Baker rifle (napoleonic `baker_rifle`)

| Item | Field | Current | Historical value/range | Source | Recommendation |
|---|---|---|---|---|---|
| baker_rifle | rof | 1.0 /min | Rifles were slower than smoothbores. Commonly cited as about 2/min in practice. Not confirmed in this pass. | none | **CHECK** (1.0 may be low; find Baker rifle drill figures). |
| baker_rifle | p_hit (0, 100, 200, 300 m) | 0.20, 0.09, 0.045, 0.015 | No source. | none | **UNVERIFIED.** |
| baker_rifle | range | 300 m | Effective about 200 yd. | none | **UNVERIFIED.** |
| baker_rifle | misfire / rain | 0.12 / 0.45 | As for musket. | none | Same formula problem as musket. |

### Long rifle (`long_rifle`), cavalry carbine (`carbine`)

| Item | Field | Current | Historical value/range | Source | Recommendation |
|---|---|---|---|---|---|
| long_rifle | rof | 0.8 /min | Pennsylvania long rifle about 1/min is a common claim. | none | **UNVERIFIED** (plausible). |
| carbine | rof | 1.2 /min | No source. Carbines loaded from the saddle or standing; no checked figure. | none | **UNVERIFIED.** |
| carbine | range | 120 m | No source. | none | **UNVERIFIED.** |

### ACW

| Item | Field | Current | Historical value/range | Source | Recommendation |
|---|---|---|---|---|---|
| rifle_musket | rof | 2.0 /min | 2-3 rounds/min. | [Springfield Model 1861, Wikipedia](https://en.wikipedia.org/wiki/Springfield_Model_1861) (secondary, via `missile_and_firearms.md`) | **OK.** |
| rifle_musket | misfire | 0.04 | 1834 figure for **percussion** caps: about 1 in 166 (about 0.6%). Repo is about 7x higher. Percussion is the relevant mechanism for the rifle-musket. | CivilWarTalk, as above (secondary) | **CHECK.** Consider 0.01-0.02. |
| rifle_musket | rain_misfire | 0.15 | Percussion caps are robust (research). | `missile_and_firearms.md` section 6 | Same formula problem. Fix the formula, then re-check the value. |
| rifle_musket | range | 450 m | Effective 200-400 yd (about 180-365 m), reliable to about 500 yd; max about 900-1000 yd (research). | `missile_and_firearms.md` section 3.1 | **OK** as effective range. |
| rifle_musket | p_hit (0, 100, 200, 300, 450 m) | 0.12, 0.05, 0.025, 0.012, 0.004 (keys: 0, 50, 100, 200, 300, 450) | Research battle-factor reasoning: about 0.35 / 0.20 / 0.12 at 100 / 200 / 300 m trial-to-battle (E). Griffith implies very low battle hits; Hess implies higher. | `missile_and_firearms.md` section 3.2 | **UNVERIFIED** and not reconciled: at 100 m repo is 0.05 vs research 0.20 "trial" at 100 m. Decide the battle factor. |
| rifle_musket | lethality | 0.95 | Research: 0.3 (E). | `missile_and_firearms.md` section 3.1 | **CHECK / likely WRONG vs research** (same as musket). |
| breech_carbine | rof | 5.0 /min | Sharps and Burnside carbines claimed 4-8/min (aimed); no checked source. | none | **UNVERIFIED.** |
| breech_carbine | ammo | 80 | No source. | none | **UNVERIFIED.** |
| napoleon_round (12-pdr solid shot) | rof | 1.5 /min | About 2 roundshot/min in battle. | `missile_and_firearms.md` section 4.1 (historyofwar, secondary) | **OK.** |
| napoleon_round | range | 1500 m | Effective about 800 yd (about 730 m), bounce and graze further. | `missile_and_firearms.md` section 4.1 | **OK** as a bounce maximum. Note p_hit at 1500 m (0.08) is then doing the work. |
| napoleon_round | lethality | 0.45 | Research: 0.2-0.5 casualties per casualty-producing hit (E). | `missile_and_firearms.md` section 6 | **UNVERIFIED** (low confidence per research). |
| napoleon_canister | pellets | 27 | **27 balls** (12-pdr, M1841 howitzer and M1857 Napoleon; balls about 1.46-1.49 in). | [Wikipedia, M1841 12-pounder howitzer](https://en.wikipedia.org/wiki/M1841_12-pounder_howitzer); [HistoryNet, canister and grape](https://historynet.com/canister-and-grape-you-wouldnt-want-to-get-hit-with-either/) | **OK.** This is the reference value. |
| napoleon_canister | range | 400 m | Effective 200-400 yd; case shot to 600-700 m (research). | `missile_and_firearms.md` section 4.2 | **OK.** |
| rifled_shell | lethality | 0.06 | Research: 0.2-0.5 casualties per shell (E, low confidence). | `missile_and_firearms.md` section 4.3 | **UNVERIFIED.** Compare by casualties/round, not by lethality alone. |
| rifled_shell | range | 2000 m | No checked source. | none | **UNVERIFIED.** |

### Napoleonic artillery

| Item | Field | Current | Historical value/range | Source | Recommendation |
|---|---|---|---|---|---|
| roundshot_6 | rof 1.5, range 1300, lethality 0.35 | | Rate about 2/min (research). Range as above. | `missile_and_firearms.md` section 4.1 | **OK** on rate. Range and lethality UNVERIFIED. |
| roundshot_9 | rof 1.3, range 1500 | | As above. | as above | **UNVERIFIED.** |
| roundshot_12 | rof 1.2, range 1700, lethality 0.5 | | As above. | as above | **UNVERIFIED** (1.2 is slightly below the 2/min research figure). |
| roundshot_3 | rof 1.8 | | No checked source. | none | **UNVERIFIED.** |
| canister_6 | pellets 60 | | Unverified. Searches found no British 6-pdr ball count (one unverified claim of 76 balls; no source found). | [napoleonguide, artillery ammo](https://napoleonguide.com/artillery_ammo.htm) (fetched; no counts) | **UNVERIFIED.** Find a period ordnance table. |
| canister_12 | pellets **100** | | **27 balls** (see napoleon_canister). The 100 figure has no source and is about 3.7x the evidence. | as above | **WRONG.** Set to 27 unless a primary source shows a different count for the period in question. Then re-derive `p_hit` and check the output casualty rate (research: 2-5 casualties/round at 100-200 m, low confidence). |
| canister_12 | rof 1.6, range 550 | | Research: about 3 canister/min. | `missile_and_firearms.md` section 4.2 | **CHECK**: 1.6 is below the research 3/min. |
| canister_3 | pellets 30, rof 2.2 | | No checked source. | none | **UNVERIFIED.** |
| howitzer_shell | rof 1.0, lethality 0.05, blast 4 m | | Research: 1-2/min; lethality 0.2-0.5 per shell (E). | `missile_and_firearms.md` section 4.3 | **CHECK**: 0.05 vs research 0.2-0.5 per shell; not directly comparable because of the `shell` formula (density x area). |

### Medieval and ancient bows, javelins, slings, engines

| Item | Field | Current | Historical value/range | Source | Recommendation |
|---|---|---|---|---|---|
| longbow (medieval) | rof | 8 /min | About 10 aimed/min, 5-6/min sustained (Simon Stanley would not exceed 6/min with heavy bows). | [Tastes of History, "dispelling some myths"](https://www.tastesofhistory.co.uk/post/dispelling-some-myths-archers-shooting-twelve-arrows-a-minute) (secondary, quoting Strickland & Hardy p. 31, not accessed) | **CHECK**: set sustained to about 6, burst 10. |
| longbow | range | 280 m, p_hit 0.006 at max | Effective about 200 yd (about 180 m); bodkin about 320 yd (about 290 m); flight 350 yd. | [Archers of Ravenwood](https://www.tastesofhistory.co.uk/post/dispelling-some-myths-archers-shooting-twelve-arrows-a-minute) (secondary; the 200 yd figure was not traced to Strickland & Hardy) | **OK.** |
| longbow | ammo | 72 | Sheaf = 24. Research campaign range 24-60 (E). | `missile_and_firearms.md` section 1.1 | **CHECK**: 72 is above the research range. |
| longbow | lethality | 0.55 | Research: 0.15 unarmoured, 0.05 mail, 0.02 plate (E). | `missile_and_firearms.md` section 6 | **CHECK / likely high vs research** (about 3.7x). |
| longbow | pen | 0.5 | No reliable penetration figure found (research says so). | `missile_and_firearms.md` section 1.1 | **UNVERIFIED.** |
| longbow | fear 1.4 | | No source. | none | **UNVERIFIED.** |
| composite_bow (ancient) | rof 6, range 220, ammo 60 | | 6-12 aimed/min (research, marked M); effective 150-200, max 300+ m (research). | `missile_and_firearms.md` section 1.2 | **OK** within range. Ammo UNVERIFIED (research 30-60). |
| cretan_bow, horse_bow | rof 6 / 5, ranges 200 / 150 | | No checked source. | none | **UNVERIFIED.** |
| indian_longbow | rain_misfire 0.5 | | A bow does not misfire. | none | **WRONG (category error)**: remove `rain_misfire` from bows, or model bowstring wetness as accuracy x0.9 (research). |
| javelin | range 35, p_hit 0.3 at 0 | | Research: javelin effective about 20-30 m (Roman, sourced "in general"). | `close_order_infantry.md` section 4 | **OK.** |
| pilum | range 25 m | | Experimental max about 33 m; effective 15-20 m (research, Wikipedia, unrv). | `missile_and_firearms.md` section 1.5, [UNRV, pilum](https://unrv.com/military/pilum.php) | **CHECK**: max 25 is below the cited 33 m experimental max. Effective values are fine. |
| pilum | ammo 2, pen 0.65 | | Research: 1-2 per man; pen unverified. | research section 1.5 | ammo OK; pen **UNVERIFIED.** |
| sling | range 140 | | Effective 50-100 m (research, marked M); other secondary claims 150-250 m effective, 300-400 m maximum (Wikipedia; a forum citing experiment, low confidence). | `missile_and_firearms.md` section 1.4; [Wikipedia, sling](https://en.wikipedia.org/wiki/Sling_(weapon)); [slinging.org](https://slinging.org/44.html) | **CHECK**: 140 m is probably under-ranged. Use 150-200 m effective with the research caveat. |
| sling | rof 5, lethality 0.35 | | 4-8/min (research, M). | research section 1.4 | rof **OK**; lethality **UNVERIFIED**. |
| scorpion | range 350, rof 2, crew 2, pen 0.9 | | No checked source. | none | **UNVERIFIED.** |
| thrown_axe | range 20, rof 2 | | No checked source. | none | **UNVERIFIED.** |

---

## Table 2: Formations (`common.json`)

Columns: item | field | current value | historical value/range | source | recommendation. Frontage: British line 22 in (0.56 m), French line 26 in (0.66 m) (research, secondary; primary 1792 text not reached). Asclepiodotus for Greek intervals (checked, primary).

| Item | Field | Current | Historical value/range | Source | Recommendation |
|---|---|---|---|---|---|
| line2 (British) | file_w | 0.6 m | 22 in = 0.56 m (British, secondary). Between 0.56 and 0.66. | `close_order_infantry.md` section 6; `formations_catalog.md` (secondary) | **OK.** |
| line2 / line3 | rank_d | 1.0 m | Rank interval "one pace" (about 0.76 m, from a forum citing Nafziger, not verified). | [re-enactor forum, 1792 discussion](https://www.tapatalk.com/groups/2nd95thrifles/sir-henry-clinton-on-drill-t1384-s30.html) | **CHECK.** 1.0 is probably generous for a close-order rank; 0.76-1.0 is the defensible band. Verify in the 1792 text. |
| line2 | ranks 2, fire_ranks 2 | | British 2-rank line, both ranks fire (research). | research sections 6 and 10 | **OK.** |
| line3 | ranks 3, fire_ranks 2 | | Third rank does not fire; front-rank kneel is a common drill detail (not verified). | research section 6 | **OK**, with the assumption noted. |
| column | file_w 0.65, ranks 9 | | Napoleonic columns 4-20 ranks (research table); 16 for divisions. | `close_order_infantry.md` section 10 | **OK** (battalion column). |
| mass_column | ranks 24, file_w 0.65 | | Division or attack column (d'Erlon, research says 16 ranks). | `formations_catalog.md` | **CHECK**: 24 is above the research's 16. |
| square | ranks 4, fire_ranks 2 | | Typically 4-6 ranks, hollow squares (research, flagged U). | `formations_catalog.md` | **UNVERIFIED** (depth). |
| march | file_w 1.0, rank_d 1.2, files 4 | | No frontage source. | none | **UNVERIFIED.** |
| skirmish | file_w 3.0, rank_d 4.0 | | Research section 10: 1.5-2.0 m per man. Research master table: 3-6 m (E). **Conflicts with itself.** | `close_order_infantry.md` section 10; `formations_catalog.md` | **CHECK**: pick one. Light skirmish 1.5-2 m (the research's section 10 figure); keep 3 m only for loose order. |
| hoplite_phalanx | file_w 0.9, rank_d 1.0, ranks 8, melee 2.5 | | Asclepiodotus: compact (close) order is 2 cubits per man (about 0.91 m); locked shields 1 cubit (about 0.46 m); open 4 cubits (about 1.83 m). Aspis about 0.9 m. Depth 8 standard (Thucydides, Herodotus). Fighting ranks 2-3 (research). | [Asclepiodotus, Tactics ch. IV (fetched, Loeb 1928)](https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Asclepiodotus/4*.html); research section 1 | **OK** (frontage). Fighting ranks 2.5 is at the upper end of the 2-3 range: **OK**. |
| sarissa_phalanx | file_w 1.0, rank_d 1.0, ranks 16, melee_ranks 5 | | 16 x 16 syntagma (Arrian, Asclepiodotus, secondary). Compact 2 cubits (0.91 m) per file; locked 1 cubit (0.46 m). Five projecting ranks (Polybius, sourced). | Asclepiodotus (fetched); `close_order_infantry.md` section 3 | **OK.** Note: a combat "locked" phalanx would be about 0.46 m per file, so 1.0 represents the compact interval, not the locked one. Document the choice. |
| shield_wall | file_w 0.75, rank_d 0.9 | | Hastings shield wall: no checked figure. | `formations_catalog.md` (E) | **UNVERIFIED.** |
| manipular | file_w 1.0, rank_d 1.2, ranks 8 | | 120-man maniple reconstructed at 10-12 ranks deep (research, estimate). Polybius close order about 0.9 m per man (secondary reading). | `close_order_infantry.md` section 4; imperiumromanum.pl (secondary) | **CHECK**: ranks 8 vs 10-12. Frontage 1.0 is defensible. |
| deep_mass | file_w 0.8, rank_d 0.9, ranks 20 | | Swiss/landsknecht 10-16 ranks, tercio pikes about 10 (research). | `close_order_infantry.md` section 5 | **CHECK**: 20 above the research range; UNVERIFIED for Swiss pike blocks. |
| mounted_wedge | file_w 1.0, rank_d 3.0, ranks 6 | | Horse length about 2.5 m plus spacing. Not verified. | none | **UNVERIFIED.** |
| cav_line | file_w 1.0, rank_d 3.0, ranks 2 | | Cavalry frontage knee to knee about 0.9-1.0 m (general knowledge, not checked). | none | **UNVERIFIED** (plausible). |
| cav_column | file_w 1.0, rank_d 3.0, ranks 8 | | Not verified. | none | **UNVERIFIED.** |
| cav_loose | file_w 2.5, rank_d 4.0 | | Not verified. | none | **UNVERIFIED.** |
| chariot_line | file_w 6.0, rank_d 8.0 | | Not verified. | none | **UNVERIFIED.** |
| archer_block | ranks 5, fire_ranks 5 | | No source. Five firing ranks is doubtful for a block: longbowmen firing over the front rank is plausible at high angle, but the block-wide fire count (`fire_ranks = ranks`) is unverified. | none | **CHECK.** Consider fire_ranks 3. |
| battery | file_w 18, rank_d 30 | | Not verified. | none | **UNVERIFIED.** |
| limbered | file_w 6, rank_d 40 | | Not verified. | none | **UNVERIFIED.** |
| elephant_line | file_w 30, rank_d 8 | | Elephant screen spacing not checked against Hydaspes or Zama sources (research flags Zama lane as U). 30 m per beast is very wide and needs a source. | `formations_catalog.md` (E) | **UNVERIFIED** (flag). |
| open_order | file_w 1.5, rank_d 1.2 | | Asclepiodotus open order 4 cubits (about 1.83 m) per man. | Asclepiodotus (fetched) | **CHECK**: 1.5 is below the 1.8 m open-order figure. Use 1.8 for Greek open order. |
| awi_line | file_w 0.9, rank_d 1.0, ranks 2 | | AWI open order 0.7 E (research) vs repo 0.9. | `formations_catalog.md` (Continental line 0.7 E) | **CHECK**: research gives 0.7; repo 0.9. |

Formation terrain values in `common.json` (`foot`, `horse`, `disorder`, `cover_fire`, `block_h`, etc.) are design estimates. I did not verify any terrain multiplier against a source in this pass; they are **UNVERIFIED**.

---

## Table 3: Unit types (movement, load, crew)

Speed is stated in m/s. Paces are converted at 0.76 m (30 in; British and Prussian pace). Sources: [Ordinance of 1791, French step rates via the 1800 Hamilton letter](https://founders.archives.gov/documents/Hamilton/01-24-02-0384) (secondary, a 1800 letter describing the regulation); British 1807 step table via [Emerging Civil War](https://emergingcivilwar.com/2015/07/18/a-matter-of-tactics-revisited-1815-vs-1863-part-two-of-a-series) (secondary).

Reference values:

- Ordinary step 75-76 paces/min = **0.95-0.96 m/s**.
- French accelerated step 100 paces/min = **1.27 m/s**.
- British quick step 108 paces/min = **1.37 m/s**.
- Pas de charge (about 120/min) = about 1.5 m/s (not checked).

| Item | Field | Current | Historical value/range | Source | Recommendation |
|---|---|---|---|---|---|
| fr_line, br_line, prussian_line, austrian_line, etc. (infantry) | walk | 1.15-1.3 | Ordinary march 0.95 m/s; quick/accelerated 1.27-1.37 m/s. Repo value matches the **quick step**, not the ordinary march. | Ordinance 1791 and British 1807 (above) | **CHECK**: relabel as battle advance, or set march to 0.95 and advance to 1.25. Movement across the map is affected. |
| fr_line, br_line etc. | run | 2.6-2.9 | Pas de charge about 1.5 m/s (not checked). A 2.6-2.9 m/s figure is a run. Short final dash only. | none checked | **CHECK.** Use about 1.5-1.8 for sustained formed charges; keep the run value only for a short final dash if the engine models one. |
| spartan_hoplite, greek_hoplite, athenian_hoplite, merc_hoplite | walk 1.1, run 3.0 | | Research: walk about 1.0 m/s; final run 1.5-2.5 m/s (estimate). | `close_order_infantry.md` section 1 | **CHECK**: run 3.0 is above the research estimate. |
| phalangite (sarissa) | walk 1.1, run 2.5 | | Research: walk 0.9-1.1; the block loses cohesion above a fast trot. | `close_order_infantry.md` section 3 | **OK** on walk; run is at the top of the research range (**CHECK** only as above). |
| roman_legionary | walk 1.2, run 3.0 | | Research: marching 1.2 (estimate); closing 1.5-2 (estimate). | `close_order_infantry.md` section 4 | walk **OK**; run **CHECK** (3.0 above research). |
| velites, agrianian, balearic_slinger, cretan_archer | walk 1.3-1.4, run 3.5-4.0 | | No checked source. | none | **UNVERIFIED.** |
| Cavalry (all types) | walk 1.6-1.9, run 7.0-8.5 | | Horse walk about 1.6-1.8 m/s; gallop-charge about 7-9 m/s. Not checked against a primary cavalry source in this pass (Duffy, Muir not reached). | none checked | **UNVERIFIED** (plausible). |
| indian_elephant, african_elephant | walk 1.6, run 4.5 | | No source. | none | **UNVERIFIED.** |
| scythed_chariot, indian_chariot | walk 1.8-2.0, run 6.0-8.5 | | No source. | none | **UNVERIFIED.** |
| roman_scorpion (engine) | walk 1.0 | | No source. Mobile engine; likely fine. | none | **UNVERIFIED.** |
| Infantry `load_kg` | 10-30 | | Line infantry kit (musket about 4.5 kg, pack and equipment about 15-20 kg, plus ammunition) commonly about 22-27 kg; hoplite kit about 25-30 kg. Not checked. | none checked | **UNVERIFIED** (plausible). Note `load_kg` for cavalry and elephants is man-plus-kit, and elephants use 0; `load_kg` for elephant is not used in fatigue (`melee_phase` uses `load_kg` directly), so the elephant value 0 means zero fatigue load. Check that intent. |
| Cavalry `load_kg` | 12-34 | | Heavy cuirassier and knight armour is documented as 25-35 kg. Not checked. | none | **UNVERIFIED.** |

### Artillery crew and gun-to-round mapping

| Item | Field | Current | Historical value/range | Source | Recommendation |
|---|---|---|---|---|---|
| foot_art_6 (6-pdr) | crew_per_gun 8, weapons roundshot_6 + canister_6 | | Crew per gun about 7-8 (not checked). | none | **UNVERIFIED.** |
| foot_art_9 (9-pdr / 8-pdr) | crew_per_gun 10, weapons roundshot_9 **+ canister_12** | | A 9-pdr should use a 9-pdr canister. Using 12-pdr canister (100 pellets, now shown to be 27) is a mapping error. | `napoleonic.json` | **WRONG** mapping. Add a canister_9 round with a sourced count, or document the substitution. |
| foot_art_12 (12-pdr with howitzer) | crew_per_gun 13 | | 12-pdr crew about 9 for Napoleon (ACW table below); 13 likely high. | research ACW reference; not checked for Gribeauval | **CHECK.** |
| horse_art (6-pdr) | crew_per_gun 9 | | Not checked. | none | **UNVERIFIED.** |
| awi_art_3 | crew_per_gun 7, roundshot_3 + canister_3 | | Not checked. | none | **UNVERIFIED.** |
| acw_art_napoleon | crew_per_gun 20 | | Napoleon crew per gun about 9 (Civil War reference, secondary). Per gun with caissons and drivers could reach 20-ish; the field is not defined. | [HistoryNet](https://historynet.com/canister-and-grape-you-wouldnt-want-to-get-hit-with-either/) (secondary) | **CHECK.** Define `crew_per_gun` as "all men per gun incl. caisson", or use 9 for gunners and a separate field. |
| acw_art_napoleon, acw_art_rifled | weapon `crew` = 9 (napoleon_round, rifled_shell) | | `crew` on the weapon is read by no code path in `weapon_count` (it uses unit `crew_per_gun`). | `combat.rs` lines 69-82 | **Data hygiene:** dead field. Remove or wire it. |
| roman_scorpion | crew_per_gun 2 | | No checked source. | none | **UNVERIFIED.** |
| indian_chariot | crew 6 | | No source. | none | **UNVERIFIED.** |

---

## Table 4: Code-level findings that change the physical outcome

| Location | What the code does | Physical issue | Recommendation |
|---|---|---|---|
| `combat.rs` line 125 | `let wet = self.env.rain;` raw, unclamped, unit-less | The rain input has no documented unit. Smoke and wetness code treats it as mm/h-like (`rain * 0.5 * dt/3600`), but misfire treats it as a 0-1 fraction. | Clamp to 0..1 for misfire and document the input's unit in `env.rs`. |
| `combat.rs` line 189 | `misfire = w.misfire + w.rain_misfire * wet` | Additive. At rain 1.0 a musket misfires 70% of the time. | Use `misfire = w.misfire * (1 + k * wet)` (k about 1.5) and cap at about 0.6. |
| `combat.rs` line 190 | `rof = w.rof * drill * condition * (1-misfire).max(0.05)` | Misfire is applied as a rate multiplier, so a 70% misfire leaves 0.3 of the rate. This is right in form, wrong in magnitude. | Fix 189 first. |
| `combat.rs` line 201 | direct p = `p_at(r) * fire_mult * target_mult * cover * vis * qual * first_mult * elev / missile_def` | `qual` = 0.6 + 0.8 x (0.7 quality + 0.3 experience) x leadership, so it ranges about 0.6-1.4 and roughly 1.0 for average troops. `first_mult` doubles the first volley for muskets (`first_volley` 2). The p_hit tables are therefore not raw battle values; they are multiplied again. Recheck the musket p_hit against this stack. | Document the effective p. Keep p_hit as "per shot at a standing target, average quality, no first volley". |
| `combat.rs` line 205 | canister: `cas = shots * pellets * p * lethality * defeat` | Pellet count multiplies casualties linearly. The canister_12 100-pellet error is a 3.7x overstatement by itself. | Fix pellets first (summary item 1). |
| `combat.rs` line 209 | roundshot p clamped to 0.95 | Fine. | None. |
| `combat.rs` line 198 | `supp = shots * suppression / men` | Not physical; no source. | Leave as UNVERIFIED. |
| `data.rs` line 94 doc | "rain_misfire: Fraction of shots lost to misfire in heavy rain (flintlock ~0.5)" | Documentation contradicts code (code uses it additively scaled by an unclamped input). | Align doc and code. |

---

## Errors in the existing research docs (for the record)

- `close_order_infantry.md` section 6: "Speed 0.6-0.7 m/s at the ordinary step (75 paces/min)". Arithmetic: 75 x 0.76 m = 57 m/min = **0.95 m/s**. Table row "0.65 (75 pace/min)" carries the same error.
- `missile_and_firearms.md` section 1.5 gives pilum max 33 m, but `ancient.json` sets pilum range 25 m. Repo and research disagree; decide.
- `formations_catalog.md` master table gives Continental line file width 0.7 E; `common.json` `awi_line` file_w is 0.9.
- `close_order_infantry.md` section 10 gives skirmish order frontage 1.5-2.0 m; section 6 gives 3 m-class looser values. Internally inconsistent (see Table 2).

---

## Sources cited in this audit

Fetched (primary or near-primary):

- Asclepiodotus, *Tactics* ch. IV, Loeb 1928 via Perseus/Thayer: https://penelope.uchicago.edu/Thayer/E/Roman/Texts/Asclepiodotus/4*.html
- historyofwar.org, Brown Bess: https://www.historyofwar.org/articles/weapons_brown_bess.html
- napoleonguide.com, artillery ammunition (no ball counts found): https://napoleonguide.com/artillery_ammo.htm

Search results (secondary; read as summaries):

- HistoryNet, canister and grape (27-ball 12-pdr count): https://historynet.com/canister-and-grape-you-wouldnt-want-to-get-hit-with-either/
- Wikipedia, M1841 12-pounder howitzer (27 balls): https://en.wikipedia.org/wiki/M1841_12-pounder_howitzer
- Ordinance of 1791 step rates via Hamilton correspondence: https://founders.archives.gov/documents/Hamilton/01-24-02-0384
- British 1807 step table via Emerging Civil War: https://emergingcivilwar.com/2015/07/18/a-matter-of-tactics-revisited-1815-vs-1863-part-two-of-a-series
- CivilWarTalk, misfire rate (1834 trial figures, unsourced): https://civilwartalk.com/threads/misfire-rate.222197/
- Tastes of History, longbow rate of fire (Strickland & Hardy as quoted): https://www.tastesofhistory.co.uk/post/dispelling-some-myths-archers-shooting-twelve-arrows-a-minute
- historynet.com review of Hughes, *Firepower* (no tables): https://historynet.com/book-review-firepower-weapons-effectiveness-on-the-battlefield-16301850-major-general-bp-hughes-mh/
- Wikipedia, sling: https://en.wikipedia.org/wiki/Sling_(weapon)
- slinging.org: https://slinging.org/44.html
- UNRV, pilum: https://unrv.com/military/pilum.php
- Imperium Romanum, legion frontage (secondary): https://imperiumromanum.pl/en/curiosities/space-in-formation-and-width-of-front-of-roman-legion/amp/

Cited from the existing research docs (not re-checked here): `missile_and_firearms.md`, `formations_catalog.md`, `close_order_infantry.md`, including their Armchair General, Springfield, Civil War Medicine and historyofwar references.

## Gaps and what would close them

1. **Hughes, *Firepower* (1997)**: battle hit rates for smoothbore and rifle-musket. This decides the musket and rifle `p_hit` and lethality (summary items 5 and the musket rows). Highest priority.
2. **1792 British Rules and Regulations** and **1791 Règlement**: line file and rank intervals, drill rates, and charge pace. Fixes the frontage and rank rows and the walk/run labels.
3. **1834 British musket trial report**: confirm the 1-in-6.5 flintlock misfire and the 1-in-166 percussion figure.
4. **Period ordnance tables** (British 6-pdr and 12-pdr canister ball counts; Gribeauval 12-pdr canister). The 27-ball US figure is confirmed; the other canister counts are not.
5. **Strickland & Hardy, *Longbow*** (p. 31 and Mary Rose data), and Mary Rose arrow weights. Needed to set longbow `rof` and `pen` on a primary basis.
6. **Muir, *Tactics and the Experience of Battle*; Duffy, *The Military Experience*; Haythornthwaite, *Napoleonic Source Book***: cavalry gait speeds, horse sustain times, and infantry loads. Not reached.
7. **Polybius XVIII and Vegetius III** for maniple depth and the Roman interval. The Asclepiodotus intervals were checked; the Roman sources were not.
8. **Bert Hall, *Weapons and Warfare in Renaissance Europe*** and **Goldsworthy, *The Roman Army at War***: not reached; cited only in the brief.

Items marked UNVERIFIED should not be changed on the strength of this audit alone. Items marked WRONG are contradicted by a checked source or by the code's own documentation, and should be fixed or resolved before the next calibration run.
