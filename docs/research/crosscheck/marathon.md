# Cross-check: scenarios/marathon.json vs Wikipedia "Battle of Marathon"

Scope: strength sums, checkpoint bands and times, and internal consistency of each checkpoint's `desc` with its numbers. Read-only; no other files edited.

Source: Wikipedia, "Battle of Marathon" (fetched once). Quotations below are as returned by the fetch tool, not verified verbatim against the live page. Re-check any quoted wording before citing it.

## 1. Strength sums

| Side | Scenario | Wikipedia | Verdict |
|---|---|---|---|
| Athenians + Plataeans | 10,000 (Athenians 4x900 + 2x900 + 4x900 = 9,000; Plataeans 1x1,000) | Infobox "10,000–11,000 men". Nepos, Pausanias, Plutarch: 9,000 Athenians + 1,000 Plataeans. Justin: 10,000 + 1,000. | Agrees |
| Athenians alone | 9,000 | 9,000 (Nepos, Pausanias, Plutarch) or 10,000 (Justin) | Agrees with the lower figure |
| Persians (infantry) | 25,000 (west 8x1,000; centre 8x1,000; east 9x1,000) | Modern estimates "25,000 infantry", range 20,000–100,000. Ancient figures 200,000–600,000 (Simonides, Nepos, Plutarch, Pausanias, Suda, Plato, Lysias, Justinus). | Agrees with the modern consensus. Ancient figures deliberately excluded (fine, but say so in the scenario notes). |
| Persian cavalry | not modelled | about 1,000 (unengaged) | Acceptable omission |
| Persian fleet | not modelled | 600 triremes (Herodotus) | Acceptable omission |

Strength is not a disagreement. Only the source-reliability note (section 4) needs attention.

## 2. Checkpoints that disagree with Wikipedia or with their own desc

Wikipedia gives **no clock times** for any phase. Every `at`, `from`, `to` value in the scenario is therefore a design estimate. Where a time is checked against its own desc, the check below is internal consistency only.

### 2a. Band or time disagrees with its own desc

**persian_breaks** (grade A, army_breaks, 08:00–09:30)
- desc: "collapses 45-150 min after contact".
- Contact is `centre_contact` at 07:20–07:40. So 45–150 min after contact is about 08:05 to 10:10. The window 08:00–09:30 covers only about 60–120 min after a 07:30 contact.
- The window and the desc disagree. Also, the grade A rests on a time that Wikipedia does not support at all. Grade should be B.

**persian_centre_routs** (grade B, routs, 07:45–09:30)
- desc: "breaks only after the wings turn in on it".
- The wing turn-in checks (`mar_right_closes`, `mar_left_closes`) are at 08:20. The window opens at 07:45, before the wings turn in. Window start should be 08:20.

**mar_centre_pushed** (grade B, position, pos [1440, 1250], tol 250)
- desc: "Point 250 m short of the Persian line".
- The Persian centre line is at y 770 (`persian_centre` line). 250 m short of it is y about 1020. The position y 1250 is about 480 m from the line. The coordinate and the desc disagree.
- The desc's own push distance (200–400 m from contact at about y 800) gives y 1000–1200, which also points to about 1020.

**mar_right_closes** (grade B, position, at 08:20, pos [1550, 950])
- desc: "about 45 min after the centre push, within the M7 window (wing envelopment 60-90 min after contact)".
- The centre push is at 07:55. 08:20 is 25 min after it, not 45. 45 min after 07:55 is 08:40.
- Relative to contact (07:20–07:40), 08:20 is at the earliest edge of the 60–90 min window. 08:40 is inside it for any contact time in that range.

**mar_left_closes** (grade B, position, at 08:20, pos [1300, 950])
- Same timing problem as mar_right_closes. Use the same fix.

**centre_pushed** (grade B, zone_held persian, zone centre_inland, at 07:55)
- desc: "drives the Greek centre 200-400 m inland before the wings turn".
- Zone `centre_inland` is c (1430, 1500), size 500x300, so y 1350–1650. A 200–400 m push from a contact front near y 800 puts the front at y 1000–1200. The zone sits 150–650 m beyond that. It does not match the desc.

### 2b. Band or time disagrees with Wikipedia

**mar_pers_killed** (grade A, Persian losses 0.22–0.30, i.e. 5,500–7,500 dead)
- Wikipedia: Persians "6,400 Achaemenid troops dead" (bodies counted on the field, "an unknown number drowned in the swamps"). Other estimates: "1,000 to 2,000 killed".
- The band contains 6,400 (0.256). It excludes the 1,000–2,000 alternative, which is 0.04–0.08 of 25,000.
- The 6,400 figure is a single-source Herodotus count. It should not be grade A. Recommend grade B, and a note that the modern estimate is outside the band.
- The desc says the band is "symmetric around the source figure". 0.256 sits 0.036 above the lower bound and 0.044 below the upper bound. Minor, but the wording is loose.

**persian_losses** (grade A, min 0.22, max 0.6)
- Same issue. 1,000–2,000 killed is outside the band. The 0.6 upper bound is loose but harmless.

**ratio** (grade B, Persian:Greek dead 12–60)
- With the 1,000–2,000 Persian alternative and 192 Athenian dead, the ratio is about 5–10:1. That is outside the band. No edit is needed unless the alternative is adopted.

**mar_greek_killed** (grade B, Greek dead 0.012–0.03)
- desc cites "203 = 0.0203 with 11 Plataeans (unverified [M])". Wikipedia does not give a Plataean death count: "does not state how many Plateans were killed". The 11 has no support in Wikipedia.
- The band itself is fine. 192 Athenian dead alone gives 0.0192. Only the desc needs changing.

**greek_losses / greek_losses_floor** (grade A / B)
- Agree. 192 / 10,000 = 1.9%. Wikipedia's "10,000–11,000" total would give 1.7%, still inside the band.

**greek_win** (grade A, winner greek)
- Agrees: "Athenian victory".

**persian_w_routs / persian_e_routs** (grade B, 07:20–08:30)
- Agree with Wikipedia's order: the wings routed the flanks first, then turned in on the centre.

**centre_not_broken** (grade B, never routs athens_centre)
- Agrees with Wikipedia: "In the center of the line the foreigners prevailed" (the centre is pushed back, not destroyed).

**shore_taken** (grade C, zone_held greek marsh_shore)
- Agrees: Wikipedia says the Persian centre broke toward the ships and some "fled into the swamps and drowned".

**callimachus** (grade C, leader_killed, 07:25–09:30)
- Wikipedia's infobox lists "Callimachus †", so the death is supported. The time window is not in Wikipedia.

**mar_persian_centre_flees** (grade C, position 09:15, pos [2100, 450], tol 350)
- Direction (toward the marsh and ships) is supported. The time is unsourced. Grade C is appropriate.

### 2c. Script notes (not checkpoints, but they contradict the sources)

**script note on the Greek advance** (Miltiades' walk)
- The note says "across ~1,200 m of plain" and quotes Herodotus "not less than 8 stadia".
- 8 stadia is about 1,480 m. The geometry from y 2250 to the target at y 780 is 1,470 m. The 1,200 m figure is wrong.

**Bowshot distance**
- The script uses "bowshot (~250 m)". Wikipedia gives a "beaten zone" of "roughly 200 m". The Persian `fire_range` is 190. Minor, but the notes should agree.

### 2d. Unsourced (no Wikipedia support)

All clock times (start 07:00, sunrise 06:00, sunset 18:30, and every checkpoint time) are not in Wikipedia. The 07:00 start and the 3.0 h duration are design choices. Note this in the grading doc.

## 3. Recommended edits

| Checkpoint id | Field | Old | New | Reason |
|---|---|---|---|---|
| persian_breaks | to / from | `from: 08:00`, `to: 09:30` | `from: 08:05`, `to: 10:00` | Matches desc "45-150 min after contact" for contact 07:20–07:40. Alternatively keep the window and change the desc to "60-120 min". Designer's choice. |
| persian_breaks | grade | `A` | `B` | Timing is not sourced in Wikipedia. |
| persian_centre_routs | from | `07:45` | `08:20` | desc says the centre breaks only after the wings turn in; the turn-in check is at 08:20. |
| mar_centre_pushed | pos | `[1440, 1250]` | `[1440, 1020]` | desc says "250 m short of the Persian line" (line y 770). Also matches the 200–400 m push. |
| centre_pushed | zone | `centre_inland`, c `[1430, 1500]` | c `[1430, 1100]` (y 950–1250) | 200–400 m push from front near y 800 gives y 1000–1200. Current zone is 500–800 m beyond the line. |
| mar_right_closes | at | `08:20` | `08:40` | desc says 45 min after the 07:55 push (= 08:40); also inside the 60–90 min window for any contact 07:20–07:40. |
| mar_left_closes | at | `08:20` | `08:40` | Same as mar_right_closes. |
| mar_pers_killed | grade | `A` | `B` | Rests on one partisan source (Herodotus). Wikipedia gives an alternative "1,000 to 2,000 killed". |
| mar_pers_killed | desc | "Herodotus 6.117 [L/S]: 6,400 = 0.256" | append: "Wikipedia notes modern estimates of 1,000-2,000 killed (0.04-0.08), which this band excludes." | Records the disagreement. Band change is a designer decision. |
| mar_greek_killed | desc | "with 11 Plataeans (unverified [M]) 203 = 0.0203" | "Wikipedia does not record a Plataean death count; 192 Athenian dead alone gives 0.0192, inside the band." | The 11 has no source. Band is fine. |
| script note (greek_army, walk leg) | note | "across ~1,200 m of plain" | "across ~1,450–1,500 m of plain" | 8 stadia is about 1,480 m; geometry gives 1,470 m. |

## 4. Source reliability (from Wikipedia, as fetched)

- Herodotus: "generally did a remarkable job", but his troop numbers and dates "should be viewed with skepticism".
- Plutarch: criticised Herodotus in an essay, calling him "Philobarbaros" ("barbarian-lover"). The Pheidippides story he transmits is "a legendary but inaccurate version of events".
- Athenian numbers: Herodotus gives no Athenian army size. Nepos, Pausanias, Plutarch: 9,000 + 1,000 Plataeans. Justin: 10,000 + 1,000. "Modern historians generally accept these numbers as reasonable."
- Persian numbers: Herodotus gives no army size, only a "large infantry that was well packed" and 600 triremes. Ancient figures run 200,000 to 600,000. Modern estimates: 20,000–100,000 infantry, consensus about 25,000.
- Ctesias: mentioned only as one of several authors giving "less detail". No reliability assessment.
- Justin and Nepos: figures given, reliability not assessed. Nepos is "a later writer", writing centuries after the battle.

Dependence on Herodotus (single source for the scenario):
- Persian dead 6,400 (bodies counted) and Greek dead 192. Both are Herodotus only, and the infobox repeats them.
- Wing-first sequence and centre push-back (Herodotus 6.113).
- Callimachus' death (Herodotus 6.114; the infobox adds the dagger).
- Flight to the marsh (Herodotus, with Pausanias 1.32 for the drownings). Grade C is correct.
- The 8-stadia approach distance.

The scenario's grade A checks for Persian losses and the Persian army break therefore rest on one partisan count and on invented timings. Recommend B for both (see table).

Wikipedia's infobox also lists "7 ships sunk", while the body says the Athenians "managed to capture seven ships". The scenario models neither. Not a disagreement with the scenario.
