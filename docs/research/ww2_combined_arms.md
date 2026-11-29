# WWII Combined-Arms Land Combat: Quantitative Research Notes (D-Day / Omaha, Kursk)

Purpose: parameter inputs for the Rust aggregate battle simulator (squad/platoon/company rectangles; fire computed per tick as expected casualties and suppression).

Provenance tags used throughout:
- [S] sourced from a fetched or searched page (URL given in Sources)
- [D] derived or assumed by this author from general knowledge; not verified against a primary document. Treat as a starting value to calibrate, not as data.

Confidence is marked where it matters. Several sources found were forum posts or game-wiki material and are flagged as such. Many standard reference numbers (Jentz penetration tables, TM 9-1907, Army Ground Forces suppression studies, Dupuy combat data) could not be retrieved in this pass; the sections that depend on them are the weakest part of this document.

---

## 1. Small arms and machine guns

**Rates of fire [S, lonesentry TTT bulletin]**
- MG42 cyclic: ~1,200 rpm per US trials; German claims up to 1,500 rpm; Infantry Journal (Jan 1944) "about 1,250 rpm." Treat 1,200 rpm as the cyclic value.
- MG34 (German comparison): ~900 rpm.
- MG42 practical light-role fire, per German doctrine as reported: best bursts 5 to 7 rounds, ~22 bursts/min under battle conditions, ~154 rounds/min effective.
- MG42 medium role: bursts of ~50 rounds with aim checks; a 50-round burst is said to be sufficient to "see" the fall of shot. Ammunition use was described as "a little higher" than the MG34.
- US view in 1944 favored slower, more accurate fire. The War Department film line "The German gunner pays for his impressive rate of fire" reflects this. Historians consider the film's comparison somewhat misleading.

**Dispersion and cone of fire [S, partial]**
- The German intelligence translation describes MG42 cone of fire as "close and dense" with a slight creep. No numeric cone dimension was found. [D] Use a cone of roughly 1 m width per 100 m of range at medium-MG range for a sustained burst, widening under vibration/fatigue. Calibrate against the DDOB/Omaha casualty records if you can obtain them.

**Rifles [D, general knowledge; verify]**
- M1 Garand: 8-round en-bloc clip, aimed rate ~25 to 30 rpm, .30-06 150 gr at ~2,800 fps.
- Kar98k: 5-round internal magazine, aimed rate ~10 to 15 rpm, 7.92 x 57 mm, ~2,800 fps.
- BAR M1918A2: ~500 rpm cyclic, practical automatic fire ~40 to 60 rpm in short bursts, 20-round magazine.
- Mortars: 60 mm M2 (max range ~1.8 to 2.0 km with full charge); 81 mm M1 (max range ~3 km). [D]

**Infantry spacing [D, doctrine-based]**
- Attack and dispersed movement: 5 to 10 m between individuals (US and German practice). Use 5 m for squad-in-attack, 10 m for skirmish and beach-crossing behavior, which also matches the observed flatness of beach casualty fields.

**Casualties from MG fire on open ground**
- No reliable per-burst casualty table was retrieved. The Army Ground Forces suppression study (the document most often cited for suppression ratios) was not located. [D] Use the model in Section 9 and calibrate.

---

## 2. Mortars and artillery

**Mortar fragmentation [S, forum-sourced; weak]**
- A forum post citing TM 9-1907 states that an 81 mm HE round covers about 3x the lethal-fragment area of a 75 mm Sherman HE round detonated 30 ft up (measured as one hit per 10 sq ft). The mortar advantage is largest against unentrenched personnel in the open.
- A training-film claim (War Department "Infantry Weapons and Their Effects") gives a 60 mm casualty radius of 17 yd. Not verified from the film.
- Dupuy/Love WWII assumption set (snippet-level only; page returned 403): ~58 ft-lb fragment energy threshold for personnel casualty; blast-fatality assumption ~430 psi. Use these as the lethality threshold if you need fragment-energy gating.

**Artillery lethal radii [D, approximate]**
- 105 mm HE, troops standing in the open: effective casualty radius ~35 to 50 m.
- 155 mm HE: ~50 to 75 m.
- 88 mm AT or flak used against troops (rare; treat as direct-fire rather than area fire).
- Prone troops in the open: casualties roughly halved relative to standing at the same round count (dispersion of fragments over the body plane). Foxhole-protected troops: ~0.25x. Bunker/casemate (overhead cover): see Section 6.

**Pre-landing bombardment accuracy at Omaha [S, partial]**
- Symonds (USNI, Naval History magazine, June 2014, via search snippet): bombs from hundreds of aircraft fell well inland; the naval bombardment was too brief to neutralize the bluff defenses; many rocket LCT salvos fell short. The USNI article itself returned HTTP 403; claims are from search-result text.
- Popular accounts: bombs fell 300 to 400 yd inland and as far as 3 mi inland. Bombers released late through cloud. Treat as secondary.
- A search-result figure for 8th Air Force accuracy late May 1944: only 37% of bombs within 300 m of the target. Scope (all Normandy operations vs. Omaha specifically) is unclear.
- Zuckerman's analysis (May 26, 1944) questioned whether bomber accuracy was enough for a successful landing. Archive: UEA Zuckerman papers (SZ/BSGF/9/3).
- Unverified claim: "13,000 tons" of bombs for Omaha; not confirmed in any retrieved source. Do not use.
- Simulation implication: bombardment should deliver a small fraction of its nominal effect on defended bluff positions. [D] Use an effectiveness multiplier of 0.1 to 0.2 for bombardment against bunkered bluff strongpoints and 0.3 to 0.5 for open-ground trenches within 1 km of the shoreline.

---

## 3. Armor: penetration, hit probability, outcomes

**Panzerschreck (RPzB 54) [S, Wikipedia]**
- Penetration of RHA: 230 mm at 90 deg, 160 mm at 60 deg, 95 mm at 30 deg.
- Effective range: 150 m (RPzB 54); ~180 m (RPzB 54/1, shortened).
- Muzzle velocity: 110 m/s. Weight 11 kg with shield.
- Backblast: rocket burns ~2 m after leaving the tube; dangerous to crew and to troops directly behind.

**88 mm KwK 36 / PaK 43 APCBC (PzGr 39) [D/partial, conflicting]**
- Jentz-attributed (via forum citation, unverified): ~185 mm at 500 m, ~165 mm at 1,000 m, ~132 mm at 2,000 m, at 30 deg plate angle. A second forum post gives 110 mm at 500 m and 100 mm at 1,000 m for a Tiger 88 with PzGr 39. The two forum sources disagree by a factor of ~1.5; treat any figure as +/-30%.
- Game-wiki data (War Thunder; not authoritative): 151 mm at 500 m, 139 mm at 1,000 m, 127 mm at 1,500 m, 0 deg. Use only as a shape check.
- Wikipedia (KwK 36) states its penetration values are for a plate at 30 deg from vertical, citing Jentz (1996). Some values are G(D) calculated rather than measured.

**75 mm M3 (M4 Sherman) [S-conflicting]**
- M61 APC: ~61 mm homogeneous at 30 deg, 500 yd (US data sheet, search text). ~69 mm vs face-hardened at same range. M72 APCBC: ~76 mm.
- Vertical armor at 500 m: ~81 mm for M61 (forum citations of TM 9-1907). A separate forum cites ~100 mm at 600 yd (SHAEF appendix). Conflicting.
- Conclusion: the Sherman 75 mm was marginal against Panther/Tiger frontal armor at 500 yd. Use the 30-deg-slope M61 figure (~61 mm) for Panther frontal engagements in the simulation, with the caveat that angle-of-attack effects are not modeled in the sources retrieved.

**Armor thickness (commonly cited; [D] verify)**
- Panther glacis ~80 mm at 55 deg (effective ~140 mm); Panther mantlet ~100 mm; Tiger I front hull 100 mm at 0 deg (effective large due to ~ 80 deg hull geometry as reported in popular sources).
- Sherman front hull ~51 mm (glacis); turret front ~76 mm.
- T-34 (1943) glacis 45 mm at 60 deg; turret front 90 mm (mantlet 90 mm).
- Churchill Mk VII/Mk VI frontal ~102 mm.

**Tank-on-tank hit probability vs range [D, no sourced table found]**
- First-round hit probability by range for a crew of trained gunners at vehicle-sized target (2.5 m x 2.5 m effective):
  - 88 mm: 0.55 at 500 m; 0.40 at 1,000 m; 0.25 at 1,500 m; 0.15 at 2,000 m.
  - 75 mm M4: 0.45 at 500 m; 0.30 at 1,000 m; 0.18 at 1,500 m.
  - 76 mm (M4A2/T-34-76): 0.40 at 500 m; 0.25 at 1,000 m.
  - Treat as calibration starting points. The Dupuy combat data (Kursk, Ardennes) would give empirically derived first-round hit rates, but those tables were not retrieved.

**Kursk tank losses, 12 July 1943 [S, Dupuy Institute / Lawrence]**
- Unit-record count (Lawrence, Dupuy Institute): LSSAH 19 tanks (German); XVIII Tank Corps 81 (Soviet); XXIX Tank Corps 159 (Soviet). Soviet total 240 on 12 July.
- Wheatley (JSMS 2024, via search): 5 Panzer IVs lost by the Germans in the area per photo analysis; 200+ Soviet tanks.
- Reader comment (Stiltzkin, Dupuy blog): Soviet 12 July: 114 combat-damaged, 132 destroyed/abandoned (81 T-34 burnt, 24 Churchill of which 8 lost, 36 T-70 out of action of which 39 destroyed, 1 SU-122). German II SS Pz Corps: 12 Pz IV damaged, 1 Pz VI damaged, 11 StuG lost; 2 Marder, 1 StuG III, 4 Pz IV destroyed/abandoned.
- Commenter-derived exchange ratios: ~1:15-20 irrecoverable, ~1:4-7 combat. Flag: these are one commenter's estimates from daily reports; not authoritative.
- Dupuy Institute Kursk database (192 division-level engagements) and tank exchange-ratio series exist, but their numeric content was not retrieved (site returned 403 for several pages).

**Tank outcome categories (simulation requirement) [D]**
- Penetrate and kill (crew casualties and brew-up): high probability given penetration > frontal thickness at range.
- Immobilize (track/drive hit): ~0.25 of penetrations on the hull side.
- Damage (gun or sights): ~0.15.
- Abandon: occurs at ~0.3 of catastrophic kills, and for Soviet tanks more often after brew-up.
- Recovery rate: German repair recovered a large share of "damaged" armor at Kursk (Dupuy blog posts cover this; numbers not retrieved). Model repair with a 2 to 4 day return delay for damaged tanks in the Kursk setting.

**Tank speeds [D]**
- Sherman road ~40 km/h, cross-country ~15 to 20 km/h. Tiger I cross-country ~ 15 to 20 km/h, road ~38 km/h. T-34 road ~50 km/h, cross-country ~ 20 to 25 km/h. Beach traverse (soft sand) ~ 5 to 10 km/h.

**DD (Duplex Drive) tanks at Omaha [S, dday-overlord (article text via fetch)]**
- 741st Tank Battalion: 32 planned, 29 launched (13 from B Co, 16 from C Co; 3 halted by Ensign Sullyvan), 27 sank. 2 reached shore under their own power. Three tanks aboard LCT-600 landed at 0632 but the article counts only two crossings.
- Sank "after about ten minutes of crossing" in heavy swell; the article describes the swell as submerging the flotation skirt.
- 743rd Tank Battalion: 32 planned; not launched at sea. Captain Elder ordered direct landing because the swell was too strong. More than 40 Shermans operational by 0745. Waves up to 2 m.
- Totals as the article gives them: 64 planned DDs (Omaha). 14 tanks destroyed or abandoned by 0700 out of 58 reaching the sector.
- Note: the "27 of 29" figure is widely cited and is well supported; the "all DDs sank at Omaha" framing is a myth. The 743rd landed tanks directly.

---

## 4. Beach assault mechanics (Omaha)

- H-hour 0630 (Omaha, D-Day). Low tide 0525; first high water ~1100. A rising tide submerged obstacles about 90 min after H-hour [S, search text].
- Obstacles: hedgehogs (steel "Czech hedgehogs"), tetrahedra, and wooden posts; some topped with Teller mines. Submerged obstacles were invisible to coxswains and some landing craft were impaled or mined.
- Navy Combat Demolition Units (NCDU): planned to land at H+3. Casualty rate ~70% on Omaha [S, search text].
- Gap clearing: Army engineers worked under intense fire; later landings bunched on the few cleared channels. Not all gaps were cleared until D+2 [S, search text]. Obstacle counts and gap counts were not retrieved.
- Landing craft losses and drift: not retrieved. [D] Model drift as lateral displacement of 100 to 400 m for landings in the Omaha tide and current, with sections landing off the planned sector up to 1 km east.
- Time to clear the beach: [D] For the Simulation, model an exit-clearing process with throughput of ~1 company per 20 to 40 min per draw under fire; Dog Green and Easy Red draws were the bottleneck.
- Casualties on D-Day at Omaha: one Wikipedia mirror cites ~2,400 US casualties (killed, wounded, missing); other estimates range 9,000 to 25,000 (wide disagreement; no primary source reconciled these). Do not calibrate to either end without checking the official history (Cole, *The Oversea Operation*, not retrieved).
- Defenders: WN61 (east of WN62) had an 88 mm gun in a heavy H677 casemate; Shermans reportedly knocked it out within 30 min [S, National WWII Museum search text]. WN62 (largest strongpoint) had 76.5 mm FK M17 guns knocked out by M4 fire. Heinrich Severloh (WN62) reportedly fired ~13,500 MG42 rounds on D-Day (self-reported; treat as an upper bound).

---

## 5. Detection, concealment, smoke, command

- Sighting range for a standing soldier in open terrain: [D] 600 to 1,000 m in clear conditions, reduced to 200 to 400 m in hedgerow/bocage or built-up terrain; for a tank-sized target 1,500 to 2,500 m in good conditions.
- Concealment: [D] vegetation reduces detection probability per tick by ~50% (hedgerow) to ~90% (dense woods). Smoke blocks line-of-sight for the duration of the smoke's lifetime (~2 to 4 min for WP/HC).
- Command breakdown: at Omaha, unit cohesion broke down at the beach; individual squads and platoons acted as independent groups under junior leaders (the "initiative" effect). [D] Model as a cohesion decay parameter that increases casualties taken per unit of progress when a unit's officer count drops below 50%.

---

## 6. Bunkers and pillboxes

- German WN type Regelbau: concrete walls 1.5 to 2.5 m thick; embrasures ("Schartenstand") protect the gun crew; direct-fire HE from 105 mm and naval 14 in rounds required near-direct hits.
- Survival: [D] A casemate with 2 m reinforced concrete survives all but direct hits from 155 mm and above. Naval 14 in shells (per Omaha pre-landing) had low penetration against well-sited embrasure-facing concrete (most WN embrasures were protected by traverse walls).
- Simulation: bunker effective hit fraction 0.05 to 0.1 of nominal artillery fire; direct-fire tank guns against embrasure ~0.3 hit-to-kill; flamethrower/demolition needed for full neutralization.

---

## 7. Posture modifiers (casualty multipliers vs. standing = 1.0)

| Posture | HE/fragmentation (artillery, mortar) | Small arms (direct) | Notes |
|---|---|---|---|
| Standing / moving | 1.00 | 1.00 | Baseline [D] |
| Crouched / kneeling | 0.85 | 0.90 | [D] |
| Prone (open ground) | 0.50 | 0.60 | [D] Prone reduces fragment exposure; direct-fire exposure less so |
| Prone (scraped depression) | 0.25 | 0.40 | [D] |
| Foxhole (1-man, 0.9 m deep) | 0.20 | 0.30 | [D] |
| Foxhole (2-man, overhead cover) | 0.10 | 0.20 | [D] |
| Bunker / casemate | 0.02 to 0.05 | 0.02 to 0.05 | [D] Direct hits only |
| Armored vehicle (open top) | 0.5 | 0.25 | [D] |
| Armored vehicle (closed) | 0.1 | 0.1 | [D] |

Calibration status: none of the multipliers above were verified against a sourced table. They are reasonable starting values.

---

## 8. Suppression model (proposed)

Use a per-unit suppression state s in [0, 1] that decays and accumulates each tick.

- Accumulation per tick: s += k_sup * (incoming rounds per target-area per minute) * posture_factor, capped at 1.
- Decay: s -= k_dec * dt when not under fire; k_dec typically 0.05 to 0.1 per second for trained units, 0.02 to 0.05 for green units. [D]
- Effects: at s >= 0.5 units cease movement and return fire at 0.3 effectiveness; at s >= 0.8 they go to ground (prone) and return fire at 0.1 effectiveness.
- Suppression-to-casualty ratio: [D] for a typical MG42 burst environment, suppression events outnumber casualties roughly 3:1 to 5:1 per round expended (the ratio in the Army Ground Forces studies was not retrieved, so this is a placeholder).
- Coefficients: k_sup = 0.02 per round per target-area for MG-caliber fire; 0.05 per 105 mm HE round within 25 m of impact; 0.15 per mortar bomb within 10 m. [D] Calibrate against Omaha casualty/time records.

---

## 9. Simulation parameters

### 9a. Weapons

| Weapon | Max effective range | Cyclic / practical ROF | P(hit) first round vs tank-size target (assumed) | Lethal radius (standing, open) | Penetration (RHA-equivalent) | Source tag |
|---|---|---|---|---|---|---|
| M1 Garand | 460 m (500 yd) area | 25-30 aimed rpm | n/a (personnel) | n/a | n/a | D |
| Kar98k | 400 m | 10-15 aimed rpm | n/a | n/a | n/a | D |
| MG42 | 1,000 m (area) | 1,200 cyclic; ~150 effective bursts | n/a (personnel) | cone ~1 m per 100 m range | n/a | S (rate), D (cone) |
| BAR M1918A2 | 500 m | ~40-60 rpm practical | n/a | n/a | n/a | D |
| 60 mm mortar | 1,800 m | 20-30 rpm | n/a | 17 yd (training film, unverified) | n/a | S (weak), D |
| 81 mm mortar | 3,000 m | 15-20 rpm | n/a | ~3x 75 mm HE area (forum) | n/a | S (weak), D |
| 75 mm M3 (M4) APC M61 | 1,000 m | 10-12 rpm | 0.45 at 500 m, 0.30 at 1,000 m | HE: 25-30 m | 61 mm at 30 deg, 500 yd | S (pen), D (hit) |
| 76 mm M1 (M4A2) APCBC M62 | 1,000 m | 10-12 rpm | 0.40 at 500 m, 0.25 at 1,000 m | HE: 30 m | ~76 mm at 500 yd (M72 AP, search text) | D |
| 88 mm KwK 36 PzGr 39 | 2,000 m | 8-10 rpm | 0.55 at 500 m, 0.40 at 1,000 m, 0.25 at 1,500 m | HE: 30-40 m | ~185 mm at 500 m, 165 mm at 1,000 m, 132 mm at 2,000 m (30 deg, forum-cited Jentz; +/-30%) | S (pen, unverified), D (hit) |
| 75 mm KwK 40 L/48 PzGr 39 | 1,500 m | 8-10 rpm | 0.50 at 500 m, 0.35 at 1,000 m | HE: 25-30 m | ~120 mm at 500 m (estimate) | D |
| Panzerschreck RPzB 54 | 150 m | 1 rd | 0.5 at 50 m, 0.3 at 100 m (vs tanks) | Backblast 10 m | 230 mm at 90 deg; 160 mm at 60 deg; 95 mm at 30 deg | S (pen, range), D (hit) |
| 105 mm howitzer (M2) HE | 11 km | 2-4 rpm per battery gun | n/a | 35-50 m standing; 17 m prone | n/a | D |
| 155 mm howitzer HE | 14 km | 1-2 rpm | n/a | 50-75 m standing | n/a | D |
| 14 in naval gun (HE) | 30 km | 1 rpm per gun | n/a | 80-120 m (against troops in open) | n/a | D |

### 9b. Armor values (mm of plate, vertical/glacis as noted)

| Vehicle | Front hull | Turret / mantlet | Side | Notes | Source tag |
|---|---|---|---|---|---|
| M4 Sherman (75) | 51 at 47 deg (glacis) | 76 front | 38 | [D] verify | D |
| Panther A | 80 at 55 deg glacis (eff. ~140) | 100 mantlet (tapered) | 40 | Popular source | D |
| Tiger I | 100 at 0 deg hull; 100 turret | 100 | 80 | Popular source | D |
| T-34/76 (1943) | 45 at 60 deg | 90 mantlet | 45 | [D] | D |
| Churchill Mk VII | 102 | 102 | 76 | [D] | D |

### 9c. Suppression coefficients

| Parameter | Value | Status |
|---|---|---|
| k_sup, MG-caliber round per target-area | 0.02 | D |
| k_sup, 105 mm HE within 25 m | 0.05 | D |
| k_sup, mortar bomb within 10 m | 0.15 | D |
| Decay (trained) | 0.05 to 0.10 /s | D |
| Decay (green) | 0.02 to 0.05 /s | D |
| Suppression threshold, halt | s >= 0.5 | D |
| Suppression threshold, prone | s >= 0.8 | D |
| Suppression : casualty ratio (per round) | 3:1 to 5:1 | D (placeholder; Army Ground Forces study not retrieved) |

### 9d. Posture modifiers

See Section 7. Applied as multiplicative factors to casualty rate and to suppression accumulation (suppression accumulates at the same multiplier as casualties for HE; for direct fire use the small-arms column).

### 9e. Detection model

| Parameter | Value | Status |
|---|---|---|
| Sighting range, standing infantry, open, clear | 600 to 1,000 m | D |
| Sighting range, infantry in bocage/built-up | 200 to 400 m | D |
| Sighting range, tank-sized target, open | 1,500 to 2,500 m | D |
| Concealment, hedgerow | -50% detection rate | D |
| Concealment, dense woods | -90% detection rate | D |
| Smoke (WP/HC) duration | 2 to 4 min | D |
| Cohesion break threshold | officers < 50% of table | D |

### 9f. Beach parameters (Omaha)

| Parameter | Value | Status |
|---|---|---|
| H-hour | 0630 | S |
| Low water | 0525 | S |
| Obstacles submerged | ~H+90 min | S |
| NCDU casualty rate | ~70% | S (search text) |
| DD tanks launched/sank (741st) | 29 / 27 | S (dday-overlord) |
| Gap clearing complete | D+2 | S (search text) |
| Lateral drift in landing | 100-400 m, up to 1 km east | D |

---

## 10. Key uncertainties and gaps

1. The Army Ground Forces suppression study and the Dupuy combat data tables (first-round hit probability by range, Kursk exchange ratios) were not retrieved. Section 3 hit probabilities are assumed.
2. Penetration figures for the 88 mm and 75 mm conflict by a factor of ~1.5 across sources. Confirm against Jentz (Panzer Tracts, Tiger I) and TM 9-1907 before use in a calibrated run.
3. D-Day casualty figures for Omaha range from ~2,400 to 9,000 to 25,000 depending on source. Do not calibrate to a single value without the official history.
4. Bombardment accuracy at Omaha is qualitatively established but numerically unresolved. The 37% within 300 m figure is for a different scope.
5. Many quantities marked [D] are standard wargaming starting values, not validated data.
6. Several sites (USNI, dday-overlord content, Dupuy article pages, Love/Dupuy assumptions, Wikipedia Omaha page) returned 403 or 404 under WebFetch. Values taken from search snippets are flagged as such.

---

## Sources

- Lone Sentry, "MG42 Firing Data" (US Tactical and Technical Trends, 1944), https://lonesentry.com/articles/ttt09/mg42-firing-data.html (fetched)
- Lone Sentry, "Use of MG42" intelligence report, https://lonesentry.com/articles/intelligence-report/use-of-mg42.html (search result)
- Christopher A. Lawrence (Dupuy Institute), 12 July 1943 tank losses, https://dupuyinstitute.org/2019/07/23/tank-losses-on-12-13-july-1943/ (fetched; includes reader comments by Stiltzkin)
- Dupuy Institute, "But it really wasn't just a tank battle," https://dupuyinstitute.org/2019/07/26/but-it-really-wasnt-just-a-tank-battle/ (returned 403)
- Dupuy Institute, Losses of 32nd and 31st Tank Brigades at Prokhorovka, https://dupuyinstitute.org/2019/09/17/losses-of-the-32nd-and-31st-tank-brigades-at-prokhorovka/ (search result)
- Ben Wheatley, "JSMS 2024," https://ueaeprints.uea.ac.uk/98147/1/Wheatley_2024_JSMS.pdf (search result)
- Wikipedia, "Panzerschreck," https://en.wikipedia.org/wiki/Panzerschreck (fetched)
- Wikipedia, "8.8 cm KwK 36," https://en.wikipedia.org/wiki/8.8_cm_KwK_36 (search result; cites Jentz 1996)
- Wikipedia, "Battle of Normandy," https://en.wikipedia.org/wiki/Battle_of_Normandy (fetched; campaign totals only)
- dday-overlord.com, DD tanks article, https://www.dday-overlord.com/?p=220359 (fetched; 741st/743rd figures)
- USNI, Craig Symonds, "Navy Saved Our Hides," Naval History magazine, June 2014, https://www.usni.org/magazines/naval-history-magazine/2014/june/navy-saved-our-hides (returned 403; search-snippet claims only)
- Warhistoryonline, "10 Things That Went Badly Wrong on Omaha Beach," https://www.warhistoryonline.com/war-articles/10-things-that-went-badly-wrong-on-omahabeach.html (search result; popular history)
- National WWII Museum, John C. McManus, "Forgotten Fights: The Taking of WN61," https://www.nationalww2museum.org/war/articles/wn61-omaha-beach-fox-green-sector (search result)
- Navy Department Library, "Destroyers at Normandy," https://history.navy.mil/research/library/online-reading-room/title-list-alphabetically/d/destroyers-at-normandy.html (search result)
- Militaeraktuell, "Fatal mistake over Omaha Beach," https://militaeraktuell.at/en/fatal-mistake-over-omaha-beach/ (search result; Zuckerman analysis)
- University of East Anglia, Zuckerman archive SZ/BSGF/9/3, https://archivecollections.uea.ac.uk/sz.bsgf.9.3 (search result; catalogue entry only)
- Love/Dupuy Collection, WWII effect assumptions, https://generalstaff.org/BBOW/LOV-DUP/WW2_Effect_Assumptions.htm (returned 403; snippet-level)
- Battlefront forum posts (Jentz figures, M61 penetration, mortar radius, 88 PzGr 39). Non-authoritative; cited for conflicting values only. Examples: https://community.battlefront.com/topic/51609-81mm-mortar-effectiveness/ ; https://community.battlefront.com/topic/115702-killsuppression-radius-for-mortars/
- War Thunder wiki (game data; shape check only), https://wiki.warthunder.com/KwK36_(88_mm)

Primary references not retrieved and recommended for calibration: Jentz and Doyle, *Panzer Tracts* series (penetration and armor data); Jentz, *Dreaded Threat* (88 mm); TM 9-1907 (US ballistic tables); Army Ground Forces studies on suppression and rate of fire; Dupuy Kursk database (192 engagements); Cole, *The Oversea Operation* (Omaha casualties); Zuckerman, UEA archive files.
