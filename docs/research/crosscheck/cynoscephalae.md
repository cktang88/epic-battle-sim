# Cynoscephalae (June 197 BC): scenario cross-check against Wikipedia

Scenario: `/home/user/epic-battle-sim/scenarios/cynoscephalae.json`
Reference: Wikipedia, "Battle of Cynoscephalae", fetched once on 2026-11-29 (1 of the 3 allowed web calls).

**Caveat.** The Wikipedia text was obtained through a summarising fetch, not read verbatim. Figures and quotes below are as the summary gave them. Footnote labels are as the summary gave them ([1], [6], [a], [16], and so on). Re-check the quoted sentences against the live article before citing them. The Polybius, Livy and Plutarch texts were not consulted directly.

## 1. Strength sums

Sums are computed from `count x men` for each unit in `oob`. They match the scenario's own `desc` figures (25,872 and 27,024).

### Macedonian side

Scenario total: **25,872**. Wikipedia infobox: **25,500**. Difference: +372 (+1.5%). Within tolerance.

| Category | Scenario (men) | Wikipedia |
|---|---|---|
| Phalangites | 15,872 (right 6,144 + left head 4,096 + left tail 5,632) | 16,000 |
| Peltasts (right, "hypaspist" type, 8 x 250) | 2,000 | not separated (may sit in the 2,000 light) |
| Light infantry (Thracian/Illyrian/left, 22 x 250) | 5,500 | 2,000 |
| Mercenary hoplites (6 x 250) | 1,500 | 5,500 mercenaries and allies |
| Cavalry (Thessalian 600 + left horse 400) | 1,000 | 2,000 Macedonian and Thessalian |

Phalanx and total agree well. The category split does not. The scenario puts 5,500 in light infantry where Wikipedia has 2,000, and 1,500 mercenaries where Wikipedia has 5,500 mercenaries and allies. Cavalry is 1,000 in the scenario against 2,000 in Wikipedia.

### Roman side

Scenario total: **27,024**. Wikipedia infobox: **c. 26,000**. Difference: +1,024 (+3.9%). Within tolerance.

| Category | Scenario (men) | Wikipedia |
|---|---|---|
| Roman and Latin-ally infantry (legions, alae, tribune, velites, triarii) | 16,800 | 14,400 |
| Marines | 0 (not modelled) | 3,000 |
| Aetolian and Athamanian infantry | 8,200 (Aetolian 14 x 500 = 7,000; Athamanian 4 x 300 = 1,200) | 7,200 (Aetolian 6,000; Athamanian 1,200) |
| Roman and allied cavalry | 1,600 | c. 900 (1,300 total less 400 Aetolian) |
| Aetolian cavalry | 400 | 400 |
| Elephants | 24 men (1 unit, "8 beasts") | 20 elephants (men not given) |

Infantry overall is close (scenario 25,000 excluding cavalry and elephants, against Wikipedia's 24,600 including marines). Roman cavalry is high by about 700. Macedonian cavalry is low by about 1,000. Elephants are 8 in the scenario against 20 in Wikipedia. Marines are absent.

## 2. Checkpoints that disagree with Wikipedia or with their own `desc`

Checkpoints not listed here were checked and are consistent with Wikipedia (or cannot be tested against it). Those are: `rom_win`, `mac_losses`, `rom_losses`, `cyn_mac_killed`, `cyn_mac_captured`, `cyn_rom_killed`, `right_first`, `right_pushes`, `left_contact`, `left_routs`, `philip_lives`, `tribune_holds`, `cyn_philip_on_right_crest`, `cyn_flamininus_on_right`, and `right_unhurt` (no timing or figure in Wikipedia to test).

### 2a. Disagreements with Wikipedia

- **`mac_breaks` (desc vs band).** The `desc` says "about 2-3 h of action". The band 10:30-12:30 spans 2 to 4 h after the 08:30 start. The desc understates the band. Wikipedia gives no timing for the rout, so the band itself cannot be checked against it.
- **`right_routs` (band too wide).** Wikipedia says the Macedonian phalanx was "quickly cut down and disintegrated" once the tribune struck its rear. The band 09:45-11:45 is two hours and does not reflect "quickly". Grade A on a two-hour window gives little test value. This is not a contradiction, but the window is loose.
- **Macedonian phalanx depth.** `mac_right` phalangite unit has `ranks: 32`. Wikipedia says the phalanx line was "36 men deep". The peltast depth (16) matches. The 32 may be the scenario's own choice, or the source may say something other than 36. Needs source check before editing.
- **Roman cavalry and Macedonian cavalry.** See section 1. Not a checkpoint, but it bears on the `losses` denominators.
- **Roman elephants.** Scenario: 8 beasts. Wikipedia: 20 elephants (cited [2][3][4]). Not a checkpoint, but the figure affects the `left_routs` story ("under the elephants").
- **Marines.** Wikipedia's 3,000 marines are not in the scenario. This is an omission, not an error, and affects the Roman denominators.
- **Commanders.** Wikipedia names Heracleides of Gyrton and Athenagoras of Macedon (Macedonian side), and Amynander of Athamania (Roman side). The scenario omits all three. It attributes the Athamanians to Archedamus's brigade.
- **Flamininus's starting position.** Wikipedia says he "commanded from his left legion, advancing with it, and kept his right in reserve", and rode to the right wing only when Nicanor's troops were disordered. The scenario gives `rom_right` `leads_from_front: true` and places the right wing with the leader from the start. `cyn_flamininus_on_right` at 09:20 is consistent with the ride, but the scenario's initial placement is not. Check where the sim puts him at 08:30.
- **Philip's late position.** Wikipedia says Philip "had gone to the summit with a few cavalry to get a better view" and then fled after seeing his right collapse and left rout. The scenario keeps Philip with the right under `leads_from_front` and has no late-battle move. `cyn_philip_on_right_crest` at 08:45 is not contradicted. The late move is not modelled.

### 2b. Disagreements between a checkpoint's band and its own `desc`

- **`cyn_tribune_holds_line` (gate misdescribed).** The `desc` says the tribune moves only "once the right is winning", and that "both the Macedonian right and the Roman left must have engaged first". The script's `when` for the tribune is `engaged: mac_right` AND `routed: mac_left frac 0.3`. The actual gate is the **left** routing to 30%, not the right winning. Wikipedia's account (tribune acts on the "exposed rear of the Macedonian right" after the left is scattered) matches the script, not the desc.
- **`rom_losses` and `cyn_rom_killed` (denominator).** `rom_losses` desc says "of ~26,000". `cyn_rom_killed` uses 27,024 (the scenario's own sum). Wikipedia gives 26,000. Desc and denominator should agree.
- **`ratio` (loose and unstated basis).** `desc` cites 8000:700 (= 11.4). Wikipedia's figures give 10.7 to 11.4 (700 to 750 Roman dead). The band `min: 6.0` is loose. Whether `loss_ratio` uses killed or total losses is not stated. Total losses (13,000) against 700 gives 18.6.
- **`cyn_mac_captured` (qualifier).** `desc` says Polybius 27.6 gives "not fewer than" 5,000. Wikipedia gives 5,000 captured with no qualifier. The qualifier cannot be checked here. The `max: 0.30` is labelled as a design ceiling, which is honest.
- **`cyn_mac_killed` (citation).** `desc` cites "Plutarch Flam. 8 [B]" alongside Polybius 27.6 for the 8,000 figure. Wikipedia attributes 8,000 to Polybius and Livy, and gives no Plutarch figure. Check that Plutarch is cited for the figure and not only for the context.

## 3. Recommended edits

Edits to checkpoints are listed first. Edits to `oob` fields follow. Items marked "verify" should not be changed until the named source has been checked.

| Checkpoint / unit | Field | Old | New | Reason |
|---|---|---|---|---|
| `mac_breaks` | desc | "about 2-3 h of action" | "about 2-4 h after the 08:30 start" | Band 10:30-12:30 spans 2 to 4 h. |
| `cyn_tribune_holds_line` | desc | "both the Macedonian right and the Roman left must have engaged first" | "the Macedonian right must be engaged and the Macedonian left routed to 30% (the script gate)" | Desc misstates the `when` gate; Wikipedia supports the left-routed trigger. |
| `right_routs` | to | "11:45" | "11:00" (optional) | Wikipedia says the phalanx disintegrated "quickly" after the rear attack. |
| `rom_losses` | desc | "of ~26,000" | "of 27,024 (Wikipedia: c. 26,000)" | Desc and denominator should agree. |
| `cyn_rom_killed` | desc | (no change to numbers) | note that 27,024 is the sim denominator | Clarifies the denominator. |
| `ratio` | min | 6.0 | 8.0 (optional) | Wikipedia's 700-750 Roman dead gives 10.7 to 11.4. Also state whether killed or total losses is used. |
| `mac_right` (phalangite unit) | ranks | 32 | 36 (verify) | Wikipedia says the phalanx was 36 deep. Check the source before editing. |
| `rom_eleph` | count / men | 1 unit, 24 men ("8 beasts") | verify; keep 8 unless the source says 20 | Wikipedia says 20 elephants, cited [2][3][4]. |
| `mac_cav_r` + `mac_cav_l` | counts | 6 + 4 units x 100 = 1,000 | verify; possibly +1,000 | Wikipedia gives 2,000 Macedonian and Thessalian horse. |
| `rom_cav` | count | 8 x 200 = 1,600 | verify; possibly about 900 | Wikipedia implies about 900 Roman and allied horse. |
| `aetol` (Aetolian foot) | count | 14 x 500 = 7,000 | verify; possibly 12 x 500 = 6,000 | Wikipedia gives 6,000 Aetolian infantry. |
| `aetol` (leader) | name | Archedamus | note Amynander of Athamania (Athamanian leader per Wikipedia) | Leader naming. |
| `rom_right` (leader start) | initial position | with right from start | verify; Wikipedia has him with the left first | Affects the early phase. No checkpoint tests it. |
| Roman army | marines | none | consider 3,000 marines (or note the omission) | Wikipedia's infobox includes them. |

## 4. Source reliability (Wikipedia, as summarised)

- Infobox casualties (Macedonian): "8,000 killed, 5,000 captured" of 13,000 total. Roman: "Between 700 and 750 killed" (no citation in the infobox).
- Body: "According to Polybius and Livy, 8,000 Macedonians had been killed."
- Livy: reports that other sources give 32,000, and one writer gives 40,000. Livy "concludes that Polybius is the trustworthy source on this matter" [16]. The summary does not name the writers of the 32,000 and 40,000 figures.
- Footnote [a]: Polybius estimated 700 Roman losses; "modern estimates place this at 750 losses".
- Plutarch: cited for the *Life of Flamininus* (lifeOfTitusF-2, uchicago-15, uchicago-18). No statement on reliability.
- Valerius Antias and Appian: not mentioned in the fetched text.
- Hammond (JHS 1988, "The Campaign and Battle of Cynoscephalae in 197 BC"): listed in Further reading only. No assessment given.

**Single-source dependence.** The casualty checkpoints `cyn_mac_killed`, `cyn_mac_captured`, `cyn_rom_killed` and `ratio` all rest on the Polybius figures (8,000 dead, 700 Roman dead, 5,000 captured). Wikipedia says Livy defers to Polybius on the 8,000. So Livy is not independent confirmation of these figures. The `desc` for `cyn_mac_killed` also cites Plutarch, and the Wikipedia summary gives Plutarch no figure. Treat the casualty bands as one partisan-tradition source plus modern estimates, not as corroborated by two authors. The Roman-side figures are the most exposed, since the only modern estimate Wikipedia cites (750) is close to the Polybius 700 and does not independently test it.

**Strengths.** Wikipedia's army sizes are cited to notes [1] to [4]. The summary did not resolve these, so the source behind the 20 elephants, the 2,000 cavalry, and the 36-deep phalanx cannot be checked from this pass.
