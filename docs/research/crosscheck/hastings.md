# Hastings (14 October 1066): scenario cross-check

Scope: `scenarios/hastings.json` checked against the English Wikipedia article "Battle of Hastings" and the primary-source notes it reports. Only three web lookups were used.

**Caveat on evidence.** The Wikipedia text was obtained through a summarising fetch and a search snippet, not a verbatim read. Quotations below are the fetch/search wording and should be checked against the live article before being cited in grading. Two references in the scenario (`docs/research/conduct/hastings.md`, `docs/research/grading/hastings.md`) were not opened. Lawson, Marren and Gravett were not consulted directly; Marren's figures are as Wikipedia reports them.

## 1. Cross-check table

Scenario arithmetic is from the `oob` units (count x men). Norman total is 7,301 and English total is 7,700.

### 1a. Strengths

| Quantity | Scenario value/band | Wikipedia (modern) | Primary-source value | Agree? |
|---|---|---|---|---|
| Norman army total | 7,301 (sum of units: archers 1,600; infantry 3,200; knights 2,501) | Infobox: "estimates range from 7,000 to 12,000" (order inferred; the infobox does not label it) | None usable. Carmen and Amatus give inflated figures (Amatus: 100,000 for William) | Yes, low end of the range |
| English army total | 7,700 (west fyrd 2,850; housecarls 1,200; east fyrd 2,850; levy 800) | Infobox: "estimates range from 5,000 to 13,000" | Carmen: about 1.2 million English, per the fetch summary; unverified and not usable | Yes, inside the range |
| Norman, by command: Breton division | 1,800 (archers 400, infantry 800, knights 600) | No command figures | None | Not testable |
| Norman, by command: centre | 3,400 (archers 650, infantry 1,500, knights 1,250 incl. Odo 100) | No command figures | None | Not testable |
| Norman, by command: Franco-Flemish division | 2,101 (archers 550, infantry 900, knights 651) | No command figures | None | Not testable |
| English, by command: west wing (Gyrth) | 2,850 (6 x 475 fyrd) | No command figures | None | Not testable |
| English, by command: centre/royal | 1,200 (4 x 300 housecarls) | No command figures | None | Not testable |
| English, by command: east wing (Leofwine) | 2,850 (6 x 475 fyrd) | No command figures | None | Not testable |
| English, by command: rear levy | 800 (2 x 400) | No command figures | None | Not testable |
| Odo retinue | 100 men | Odo named; no retinue size | None | Unsourced |

### 1b. Casualties and checkpoint bands

Wikipedia gives no casualty field. Its body says casualties are unknown. Marren is cited speculatively: "perhaps 2,000 Normans and 4,000 Englishmen were killed". The body also says English dead "may be about 50 per cent of combatants, although this may be too high". Primary sources give no usable totals; Orderic's casualty figures are called "highly exaggerated".

| Quantity | Scenario value/band | Wikipedia (modern) | Primary-source value | Agree? |
|---|---|---|---|---|
| `nm_losses` (Norman dead, grade A) | 0.10 to 0.30 of 7,301 (730 to 2,190); desc "about 2,000 of ~7,500" | Marren: about 2,000 (= 27% of 7,301) | None | Yes, Marren-consistent |
| `en_losses` (English dead, grade A) | 0.40 to 0.85 of 7,500; desc "3,000 to 5,000" | Marren: about 4,000 (= 52% of 7,700) | None | Partly. The 0.85 maximum is inconsistent with the stated 5,000 upper bound (5,000/7,500 = 0.67). The 0.40 minimum excludes 3,000 dead on the 7,700 sim total (3,000/7,700 = 0.39) |
| `ratio` (en/nm losses, grade B) | min 1.3 | Marren: 4,000/2,000 = 2.0; Wikipedia "about twice" | None | Band is looser than the sources; min 1.3 is loose |
| `en_wall_holds_10` (English losses <= 12% by 10:00, grade A) | max 0.12 | No figure or timing | None | Unsourced |
| `en_pursuit_dest` (Gyrth wing losses >= 15% by 13:00, grade A) | min 0.15 | No figure | None | Unsourced |
| `en_loss_15` (English losses >= 20% by 15:00, grade A) | min 0.20 | No figure | None | Unsourced |

### 1c. Timings

| Quantity | Scenario value/band | Wikipedia (modern) | Primary-source value | Agree? |
|---|---|---|---|---|
| Start of fighting | `start` 08:45; first archery order 09:00 | "About 9 am" | ASC and Norman accounts give no clock time | Partly. 08:45 is earlier than "about 9 am" |
| Battle end | `duration_h` 9.5, so about 18:15 | "lasted until dusk"; field "mostly dark by 17:54, full darkness by 18:24" | Scenario cites ASC "about twilight" for Harold's death | Yes (roughly) |
| Harold's death (`harold_killed`) | window 15:30 to 17:45. Description reads "16:30-18:00 +-45min", which does not match the fields | "Late in the battle"; no time given | ASC: "about twilight" (per scenario's own citation; not verified here) | Partly. Fields and description disagree; the description's range is not reproduced by the fields |
| `en_breaks` (army breaks) | 16:00 to 18:30 | Pursuit and Malfosse came after Harold's death; no time | None | Consistent in order |
| Breton flight (`breton_rout`) | 10:00 to 11:15 | Breton flight is the cause of the general retreat; no time | None | Plausible, unsourced in time |
| Archers open fire (`nor_arch` at 09:00) | 09:00 | Archers first; no time | Carmen and Gesta: archers ahead of infantry | Order agrees, time unsourced |
| Infantry contact (`early_contact`) | 09:15 to 10:15 | Infantry attack after archers; no time | None | Order agrees, time unsourced |
| Cavalry attacks (10:15) | 10:15 | Cavalry in support after infantry; no time | None | Order agrees, time unsourced |
| Lull | Not modelled | "Probably early in the afternoon" | None | Scenario has no lull |
| Feigned flights | 12:30 (nor_kn1), 14:30 (nor_kn2), 14:45 (fla_kn) | Most historians agree feints occurred; William of Poitiers says twice; no times | William of Poitiers: twice | Count partly agrees. Times unsourced |

### 1d. Outcome and leaders

| Quantity | Scenario value/band | Wikipedia (modern) | Primary-source value | Agree? |
|---|---|---|---|---|
| Outcome (`nm_win`) | Norman victory | Norman victory | Norman victory | Yes |
| Harold killed (`harold_killed`) | Killed | Killed; cause (arrow in eye) uncertain, appears from 1080s on | Bayeux Tapestry caption "Here King Harold has been killed" | Yes |
| Gyrth killed (`gyrth_killed`) | Killed | Killed. Carmen says William killed him, "perhaps thinking that Gyrth was Harold" | William of Poitiers: body found near Harold's | Yes (killed). Carmen's detail disputed |
| Leofwine killed (`leofwine_killed`) | Killed | Killed (infobox marks killed in action) | William of Poitiers: body found near Harold's | Yes |
| William survives (`william_lives`) | Survives; desc "unhorsed three times" | Survives. Wikipedia says two or three horses killed under him, not unhorsed | WP: three horses killed; Carmen: two | Partly. "Unhorsed three times" is not what the sources say |
| Odo | Regiment of one 100-man retinue, attacks royal at 10:15 | Named as Tapestry commissioner; no battle role given | None | Unsourced |
| Alan the Red | Left division: Bretons, Angevins, Poitevins | Left division: Bretons, Angevins, Poitevins, Manceaux | None | Yes, but scenario omits Manceaux (minor) |
| Eustace of Boulogne | Commands right division (shared with fitzOsbern) | Seriously wounded at the Malfosse | None | Yes |

## 2. Sources considered biased or unreliable

Wikipedia's wording below is from the search and fetch summaries and must be checked against the article before citation.

- **William of Poitiers (Gesta Guillelmi).** Wikipedia: historians treat it as the main narrative but regard it as partisan. Antonia Gransden judged it "more panegyric than history", and found it biased and unreliable in its portraits of the leading figures. The author was a chaplain in William's household. It shows "marked prejudice against the Bretons". It places a papal banner in William's preparations, a detail "that appears in no more contemporary narrative". **Recommendation:** use WP for Norman-side intent and for "three horses killed"; do not use it for English-side claims or for the Breton failure as a sole basis. Wikipedia's wording is "partisan", so Breton-blame claims should be grade B or lower.
- **Carmen de Hastingae Proelio** (attributed to Bishop Guy of Amiens, written soon after 1066). Wikipedia: "generally classed as a less reliable source". It claims William killed Harold, which Wikipedia calls unlikely because such a feat would probably have been recorded elsewhere. Scholars also read it as flattering William. **Recommendation:** do not use Carmen for any strength or casualty figure. Use it only for "archers ahead of infantry" and "to open the battle with arrows", which are attested.
- **Orderic Vitalis.** Casualty figures "highly exaggerated" per Wikipedia; the one-in-four ratio "may be accurate". **Recommendation:** do not use for bands.
- **Amatus of Montecassino.** Wikipedia: "less than trustworthy", because it gives William 100,000 soldiers. **Recommendation:** exclude from strength and casualty bands.
- **William of Jumièges.** Has Harold dying in the morning, which Wikipedia calls "even more unlikely". **Recommendation:** exclude from the Harold-death window.
- **Bayeux Tapestry.** The caption supports Harold's death; the figure identification and the arrow are uncertain (restoration may have altered the arrow). **Recommendation:** use only for "Harold dies" and "Gyrth and Leofwine die", not for positions or timings.
- **Anglo-Saxon Chronicle.** Source for "about twilight" for Harold's death (per the scenario's citation; not verified here). Use it for the Harold-death window.
- **Wikipedia overall.** "Many of the primary accounts contradict each other at times, so it is impossible to provide an authoritative description of the battle."

**Recommended value basis for bands.** Strengths and casualties should rest on the infobox ranges and Marren's speculative 2,000 and 4,000, not on Carmen, Orderic or Amatus. Timings should rest on the ASC (for Harold's death) and Wikipedia's "about 9 am" and "until dusk". Timings of the feints, the Breton rout, and the cavalry attacks are not in any source reviewed.

## 3. Recommended edits

No strength changes are needed. Norman 7,301 and English 7,700 both sit inside Wikipedia's infobox ranges, and both match the scenario's "~7,500" wording.

| checkpoint id | field | current | recommended | reason |
|---|---|---|---|---|
| en_losses | max | 0.85 | 0.67 | Description says 3,000 to 5,000 of ~7,500; 5,000/7,500 = 0.67. Current 0.85 allows about 6,500 dead, which contradicts the description |
| en_losses | min | 0.4 | 0.38 | 3,000/7,700 = 0.39, so 0.40 would fail a 3,000-dead outcome on the sim's own total |
| ratio | min | 1.3 | 1.5 | Marren's 4,000:2,000 is 2.0 and Wikipedia says "about twice". 1.3 is loose enough to pass a 1.4:1 outcome, which the sources do not support |
| harold_killed | from / to | 15:30 / 17:45 | keep fields; fix description | Description cites "16:30-18:00 +-45min", which the fields do not reproduce. Either set the fields to 15:45 / 18:15 to match a 16:30 centre with +-45 min, or correct the text. Wikipedia gives no time, so the window is secondary-sourced only |
| harold_killed | desc | "16:30-18:00 +-45min" | "Harold killed late in the battle; ASC 'about twilight' (not verified here); Wikipedia gives no time" | Wording overstates the precision of the sources |
| william_lives | desc | "unhorsed three times" | "three horses killed under him (WP); Carmen says two" | Sources speak of horses killed, not of unhorsing. The check (`never: true` on leader_killed) is unaffected |
| en_wall_holds_10 | grade | A | B | No source gives a casualty figure or timing for the wall. Grade A is not supported |
| en_pursuit_dest | grade | A | B | Losses on the pursuit by 13:00 are unsourced. Keep the check but downgrade |
| en_loss_15 | grade | A | B | Same: no source gives losses by 15:00 |
| start | value | 08:45 | 09:00 (optional) | Wikipedia "about 9 am"; the first archery order is already 09:00. Keep 08:45 only if it is meant as deployment time. Low-stakes |
| odo | units[0].men | 100 | flag as unsourced | Retinue size is not in any source reviewed. Leave the value but document it as scenario-derived |
| breton_rout / early_contact / cav timings | desc | sources cited as if they support times | state as "scenario-derived; no source gives a time" | Wikipedia gives order, not clock times |
| feints (nor_kn1 12:30, nor_kn2 14:30, fla_kn 14:45) | desc | cited to William of Poitiers | state that WP gives two feints and no times | Times are not in any source reviewed |

No changes to `grading` weights are proposed. The `grading.note` already states that casualty totals are secondary-only bands, which this check confirms.
