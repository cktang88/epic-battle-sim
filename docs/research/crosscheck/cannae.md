# Cannae (216 BC): scenario cross-check

> **Superseded loss comparison.** This early review mixes field casualties with later camp surrenders. The [current grading reference](../grading/cannae.md#field-losses-and-the-camps) excludes the garrison and later surrenders. Its field prisoner band is 5.0–7.1% of 64,110. The proposed increases below are obsolete.

Scope: `scenarios/cannae.json` against the Wikipedia article "Battle of Cannae" (fetched this session) and the primary-source figures that article quotes (Polybius, Livy). Only Wikipedia was fetched here. Primary-source values are as Wikipedia reports them, not read from Polybius or Livy directly, and should be checked against the texts before the grading block is changed.

Denominators used below:
- Scenario Roman field army: 64,110 (sum of `oob` units, garrison excluded).
- Scenario Carthaginian army: 49,300.

## 1. Quantity table

### Side strengths

| Quantity | Scenario | Wikipedia (modern) | Primary source | Agree? |
|---|---|---|---|---|
| Roman total | 64,110 | 86,400 (incl. 10,000 allied garrison; field about 76,400). Text: "approximately 86,000" | Polybius 3.113: about 86,000 | No. Scenario is 25% below the 86,400 infobox total and 16% below the field army once the garrison is removed |
| Roman light infantry (velites) | 6,000 (8 x 750) | 15,000 light infantry (Roman and allied) | n/a | No. Scenario has fewer, and the allied light infantry is absent |
| Roman legionaries and allied heavy infantry | 52,000 (3 legions in 3 wings) | 55,000 (25,000 Roman + 30,000 allied) | n/a | No, about 3,000 short |
| Roman cavalry | 6,110 (2,400 citizen + 3,710 allied) | 6,400 (2,400 Roman + 4,000 allied) | n/a | Roughly. Allied horse is 290 short |
| Roman garrison | 0 | 10,000 | n/a | Excluded from scenario, not stated in scenario |
| Carthaginian total | 49,300 | 50,000 (text: "between 40,000 and 50,000") | Polybius: 50,000 (40,000 foot + 10,000 horse) | Yes |
| Carthaginian light troops | 3,200 Balearic slingers | 8,000 (6,000 skirmishers + 2,000 Balearic slingers) | n/a | No, 4,800 short of the Wikipedia LI total |
| Gauls | 18,000 (36 units x 500) | 21,000 | n/a | No, 3,000 short |
| Iberian scutarii (infantry) | 9,000 (20 units x 450) | 3,000 Hispanic infantry | n/a | No, scenario is 3x the Wikipedia figure |
| Libyan heavy infantry | 9,600 (20 units x 480) | 8,000 | n/a | Close, 1,600 over |
| Heavy cavalry (Spanish, Gallic) | 6,000 (12 x 500) | 6,000 (4,000 Gallic + 2,000 Hispanic) | n/a | Yes |
| Numidian cavalry | 3,500 (7 x 500) | 4,000 | n/a | No, 500 short |
| Carthaginian infantry + LI (all) | 39,800 | 40,000 | n/a | Yes overall; composition differs (see Iberian and Gallic rows) |

### Command strengths (scenario only)

Wikipedia gives no per-command breakdown, and no primary value was checked for these, so they are listed as scenario values only.

| Command | Scenario men | Note |
|---|---|---|
| rom_vel (velites) | 6,000 | |
| rom_cav_r (Roman horse) | 2,400 | |
| rom_inf_r (Paullus, right legions incl. triarii) | 16,640 | Paullus's wing total with horse: 19,040 |
| rom_inf_c (Servilius centre) | 18,720 | |
| rom_inf_l (Regulus, left legions) | 16,640 | Left wing total with allied horse: 20,350 |
| rom_cav_l (allied horse) | 3,710 | |
| car_sling (Balearic) | 3,200 | |
| car_cav_l (Hasdrubal) | 6,000 | |
| car_lib_w, car_lib_e (Libyans) | 4,800 each | |
| car_centre (Gauls + Iberians) | 27,000 (18,000 + 9,000) | |
| car_cav_r (Numidians, Maharbal) | 3,500 | |

### Casualty and ratio bands

Primary values as quoted by Wikipedia. Fractions use the scenario denominators.

| Checkpoint | Scenario band | Wikipedia | Primary value and fraction | Agree? |
|---|---|---|---|---|
| rom_losses (Roman killed + captured, field army) | 0.55 to 0.95 | Infobox total Roman casualties 67,500 (Livy) to 80,000 (Polybius) | Livy 67,500 / 64,110 = 1.05; Polybius 80,000 / 64,110 = 1.25; against 76,400 field: Livy 0.88, Polybius 1.05 | Partly. Livy's full total exceeds the scenario max of 0.95 |
| rom_killed_livy | 0.60 to 0.85 | Livy 48,200 killed | 48,200 / 64,110 = 0.752 | Yes |
| rom_captured | 0.05 to 0.16 | Livy 19,300 captured (4,500 in the field, about 2,000 rounded up, 12,800 in the camps); Polybius 10,000 | Livy field-only 4,500 = 0.070; Livy total 19,300 = 0.301; Polybius 10,000 = 0.156 | No. Band excludes Livy's camp surrenders, which the infobox counts |
| car_killed | 0.11 to 0.17 | Carthaginian dead 5,700 to 8,000 | Polybius 5,700 / 49,300 = 0.116; Livy 8,000 / 49,300 = 0.162 | Yes for the proposed band. Existing car_losses (0.08 to 0.16) excludes Livy |
| car_losses (existing) | 0.08 to 0.16 | 5,700 to 8,000 | 0.116 to 0.162 | Partly. Upper bound 0.16 excludes Livy's 0.162 |
| ratio (rom:car dead) | 5.0 to 15.0 | Derived 5,700 to 8,000 and 67,500 to 80,000 | Livy 48,200 / 8,000 = 6.0; Polybius 70,000 / 5,700 = 12.3 | Yes, both inside band |

### Timings

| Quantity | Scenario | Wikipedia | Primary | Agree? |
|---|---|---|---|---|
| Date | 2 Aug 216 BC, start 06:30 | 2 Aug (Macrobius, citing Quadrigarius). Derow proposes 1 July Julian; other dates proposed | n/a | Yes, with a calendar caveat. Scenario does not record the caveat |
| Opening | Velites and slingers engage 06:30; cavalry charge 06:45 | Battle opened with a cavalry fight. No hour given | n/a | Consistent, no hour to test |
| End of slaughter | duration_h 7.0, ends 13:30. army_breaks window 08:30 to 13:00 | Slaughter "continued until darkness" | n/a | Disagree. Sunset in scenario weather is 19:30 |
| Hasdrubal's rear wheel | 07:50 (tol 350 m) | No time given | Sabin (JRS 2000) "at least an hour" from contact at about 06:50, per scenario citation | Not testable from Wikipedia |
| Roman right horse broken | 06:55 to 08:20 | No time given | n/a | Not testable |
| Weather | 30 C, wind 315 at 5 | Not given | n/a | Unsourced in scenario |

### Outcome and leaders

| Quantity | Scenario | Wikipedia | Agree? |
|---|---|---|---|
| Winner | Carthage (car_wins) | Carthaginian victory | Yes |
| Hannibal survives | never (hannibal_lives) | Hannibal survives | Yes |
| Paullus killed | paullus_killed (A) | Lucius Aemilius Paullus killed | Yes |
| Varro escapes | varro_lives (C) | Varro reached Venusia with 70 horsemen | Yes |
| Servilius Geminus | rom_centre named "M. Servilius Geminus" in `name`, "Cn. Servilius Geminus" as leader | Servilius Geminus killed | Yes on death. Name is inconsistent inside the file |
| Rome sues for peace | not modelled | Rome refused peace, raised new legions | Not in scope |

## 2. Where primary sources are considered inflated or biased

Wikipedia's wording, quoted from the fetched summary. The fetch was a summarising model, so wording is close to but not verbatim the article.

- Polybius: "Some historians reject Polybius's figure as flawed but accept Livy's." The 70,000 killed figure is also impossible for the scenario, since it exceeds the 64,110 Roman field army.
- Livy: Samuels (1990) "considered Livy's figure far too high, arguing that the cavalry could not have stopped the infantry from escaping to the rear. He also doubted that Hannibal wanted a high death toll."
- Minority modern estimates: Cantalupi (1891) proposed Roman losses of 10,500 to 16,000. This is outside the scenario's rom_losses band.
- Clodfelter "questioned the Roman casualty figures, citing the scarcity and unreliability of ancient sources. He asked whether we should believe that Hannibal's 50,000 Carthaginians slaughtered 48,000 to 70,000 Romans."
- General: the article "generally says ancient troop figures are often unreliable and should be treated with caution, especially those for the Carthaginian side."

Recommendation on which value the bands should use:
- Casualty bands should be anchored on Livy's killed figure (48,200), with Polybius's 70,000 used only for the upper edge. This matches the existing rom_killed_livy band (0.60 to 0.85).
- Carthaginian losses should use Livy's 8,000 as the upper edge and Polybius's 5,700 as the lower. Both sources are needed, and the existing car_losses band misses Livy.
- Do not widen rom_losses down to the Cantalupi range. The disagreement is recorded here, and the grading note already calls the event weight low.
- Army sizes: use Polybius's 50,000 for the Carthaginians (Wikipedia agrees). The 86,000 Roman figure is accepted by Wikipedia but is a total with garrison, so it should not be used as the field army without stating that.

## 3. Recommended edits

Edits are proposals only. No file other than this report was changed.

| checkpoint id | field | current | recommended | reason |
|---|---|---|---|---|
| car_losses | min / max | 0.08 / 0.16 | 0.11 / 0.17 | Livy 8,000 / 49,300 = 0.162 is outside the current band. Aligns with car_killed. Alternatively retire car_losses in favour of car_killed plus a non-Livy check |
| rom_captured | max | 0.16 | 0.31 (and desc updated) | Livy's total captured is 19,300 (0.301), including camp surrenders. The current band counts only in-battle captures. Either widen, or rename to "captured in the field" and keep 0.05 to 0.16 |
| rom_captured | min | 0.05 | 0.05 | Keep. Covers Livy's 4,500 in-battle captures |
| rom_losses | max | 0.95 | 1.05 (or redefine denominator to field army incl. garrison, 76,400) | Livy's killed + captured 67,500 exceeds the 64,110 scenario Roman strength, so the band cannot pass as written. Pick one denominator and state it in desc |
| rom_losses | min | 0.55 | 0.55 | Keep. Consistent with Livy and Polybius. Minority estimates (Cantalupi) are outside it and are recorded in this report only |
| rom_killed_livy | desc | "45,500 infantry + 2,700 cavalry = 48,200 killed, over 64,110 (0.752)" | no change | Verified against the Wikipedia quote of Livy |
| rom_centre leader | name | "M. Servilius Geminus" (unit name) / "Cn. Servilius Geminus" (leader) | make the unit name and leader name consistent | Internal inconsistency. Wikipedia names Servilius Geminus as killed at Cannae |
| car_army / Libyans | none | | | Fine |
| car_centre (Iberians) | composition | 9,000 Iberian infantry | consider reducing Iberian units from 20 to about 7 and raising Gallic units from 36 to about 42 | Wikipedia's breakdown has Gauls 21,000 and Hispanic infantry 3,000. Totals match; mix does not. Optional |

Strength changes (optional, the totals already roughly agree for Carthage):

| unit / command | current | recommended | reason |
|---|---|---|---|
| rom_cav_l (allied horse) | 7 x 530 = 3,710 | 8 x 500 = 4,000 | Wikipedia allied horse 4,000. Closer fit with one unit added and men reduced, or keep and note |
| car_cav_r (Numidians) | 7 x 500 = 3,500 | 8 x 500 = 4,000 | Wikipedia Numidian horse 4,000 |
| car_sling (Balearic) | 8 x 400 = 3,200 | keep, note Wikipedia's 6,000 skirmishers are unmodelled | Light troops total 8,000 in Wikipedia |
| Roman legions and velites | 52,000 + 6,000 | decide whether to scale to about 76,400 (field incl. garrison) or to 86,400 | Scenario Roman army is 16% to 25% below every stated total. This is the largest single disagreement and affects every casualty fraction in the file |
| duration_h | 7.0 (ends 13:30) | consider 13.0 (ends 19:30) | Wikipedia says the slaughter continued until darkness; army_breaks window ends at 13:00 |

Key disagreements, in order of importance:
1. Roman army size: 64,110 in scenario against 86,400 total (76,400 field) in Wikipedia and Polybius. Every Roman casualty fraction depends on this.
2. rom_losses max 0.95 cannot hold Livy's total casualties against the scenario's own Roman strength.
3. Captured band (rom_captured) drops Livy's camp surrenders, so it understates the Livy total by about 0.23 of the army.
4. car_losses excludes Livy's 8,000, which is the upper edge of the sourced range.
5. Iberian and Gallic mix differs strongly from Wikipedia's breakdown, though the Carthaginian total agrees.
6. Battle end: scenario ends at 13:30; Wikipedia says the slaughter ran to darkness.
