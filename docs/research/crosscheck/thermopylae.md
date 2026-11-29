# Thermopylae (480 BC, day 3) - scenario cross-check

Sources: scenario `scenarios/thermopylae.json`; Wikipedia "Battle of Thermopylae" (fetched this session, infobox, strength, casualties, timing, sources sections); primary values as cited in the scenario (Herodotus 7.202-233). Herodotus was not re-fetched this session, so primary values are taken from the scenario citations and are marked as such.

Scenario strength totals were computed from the JSON: Greek at the pass = 5,700; Persian in the scenario = 26,000.

## 1. Comparison table

| Quantity | Scenario value / band | Wikipedia (modern) | Primary-source value | Agree? |
|---|---|---|---|---|
| Date | 20 Aug 480 BC (`-0480-08-20`), day 3 | "21-23 July, 20 August or 8-10 September 480 BC" | Herodotus gives no calendar date | Partial: 20 Aug is one of three candidates in the infobox |
| Outcome | Persian win (`persian_win`, grade A) | "Persian victory"; Persia gains Phocis, Boeotia, Attica | Pass forced, rearguard destroyed (Hdt 7.224-225) | Yes |
| Persian army broken | Never (`persian_army_holds`) | Not stated in fetched text | n/a | Not contradicted |
| Greek strength (day 3 at pass) | 5,700 (sum of units) | 7,700 total (Diodorus 7,400/7,700; modern c. 7,000) | Herodotus 5,200 (6,100 with Opuntian Locrians) | Yes, within range. Scenario is a day-3 subset and excludes Locrians |
| Persian strength (in scenario) | 26,000 at the pass | Total invasion 40,000-300,000; modern scholarly estimates 120,000-300,000 | Herodotus: millions (not usable) | Not like-for-like. Scenario models only the day-3 force |
| Spartiates | 300 (1 x 300) | Not given in fetched text | 300 (Hdt 7.202) | Yes with primary |
| Thespians | 700 (2 x 350) | Demophilus of Thespiae listed as killed | 700 (Hdt 7.222) | Yes |
| Thebans | 400 | Leontiades "surrendered" | 400 (Hdt 7.222) | Yes |
| Helots | 500 | Not given | No Thermopylae figure verified in this session | Unverified |
| Peloponnesians | 2,800 (Tegeans 500, Mantineans 500, Arcadians 1,120, Corinthians 400, Phliasians and Mycenaeans 280) | Not given | Contingent list per scenario citation; Arcadians 1,120 appears to be Arcadians plus Orchomenians | Not re-verified |
| Phocians | 1,000 (2 x 500) | Not given | 1,000 (Hdt 7.203, per scenario citation) | Yes with primary |
| Persian divisions wave1-3, archers | 4 x 1,000 each (4,000 per corps) | Not given | Not verified | Unverified |
| Immortals | 10 x 1,000 = 10,000 | Not given | 10,000 (Hdt 7.83, per scenario citation) | Consistent with primary |
| Greek dead, final day (`greek_total`) | 1,700-3,300; desc says "about 2,000 on the final day" | Probable loss 2,000 for the whole battle, including days 1-2; Cole and Livingston 4,500 of 7,000 (incl. Phocians); Herodotus 4,000 "probably too high" | 4,000 (Hdt) | Partial. Wikipedia's 2,000 is whole-battle, not final-day. Max 3,300 sits above the modern range |
| Persian dead, final day (`persian_total`) | 800-3,500; desc says 1,000-2,500 on final day | Cole and Livingston: about 1,000 total Persian casualties; Herodotus 20,000 "considered to be inflated" | 20,000 (Hdt) | Disagree. Final-day band exceeds modern whole-battle total |
| Persian:Greek dead ratio (`ratio`) | 0.5 to 5.0 | Modern figures imply about 0.2-0.5 (1,000:2,000 to 1,000:4,500) | Herodotus 20,000:4,000 = 5:1 | Disagree. Upper end is Herodotus's number |
| Spartans killed (`spartans_killed`) | 270-300 (0.9-1.0) | Not stated in fetched text | All 300 died (Hdt 7.224-225) | Yes with primary |
| Thespians killed (`thespians_killed`) | 595-700 (0.85-1.0) | Not stated in fetched text | 700 (Hdt) | Yes with primary |
| Thebans captured (`thebans_captured`) | 200-400 (0.5-1.0) | "most of whom reportedly surrendered"; "a few were slain before their surrender was accepted" | Herodotus gives no split (Hdt 7.233) | Partial. Max 1.0 conflicts with "a few were slain" |
| Thebans "thebans_yield" (desc of `thebans_captured`) | Desc claims current JSON uses min 0.9 | No such checkpoint exists in the JSON | n/a | Inconsistent. Desc is stale |
| Day 3 start | 06:00 (dawn) | "At dawn, Xerxes made libations, pausing to allow the Immortals sufficient time to descend the mountain" | Hdt 7.223-225 | Yes on dawn. Immortals' timing differs (see edit E5) |
| Hydarnes' descent order | 09:00 (`move`, with wave1 attack at 09:00) | Immortals must have time to descend before Xerxes advances | Hdt: flank march begun the night before | Disagree. Descent should precede the 09:00 attack |
| Sortie beyond the narrows | 08:50 | Not in fetched text | "at the market hour" (Hdt 7.223) | Agree with primary (sim assumption) |
| Phocians routed | 06:00-07:00 | Not in fetched text | Hdt 7.217-218 | Not contradicted |
| Middle Gate held by Persians | 12:00 | Not in fetched text | n/a | Unverified |

## 2. Primary-source values that modern scholarship rejects

Wikipedia's wording on the inflation and reliability of ancient figures:

- Lead: "Ancient authors vastly inflated the size of the Persian army."
- Opposing forces: "Modern scholars tend to reject the figures given by Herodotus and other ancient sources as unrealistic." Also: "The Greeks tended to exaggerate and dramatize the odds they had faced."
- Casualties: "The number of 20,000 Persian casualties given by Herodotus is considered to be inflated." On Greek losses, Herodotus's "4,000" is described as "probably too high", against a "probable loss of 2,000 men, including those killed on the first two days."
- Sources: Diodorus is "fairly consistent with Herodotus's writings"; Ctesias's epitome is "almost worse than useless."
- Herodotus is treated as the base for most modern work, "who usually consider Herodotus more reliable" than the other sources.

Recommendations:

- Persian dead: do not use Herodotus's 20,000 or its implied totals. Use the modern figure (about 1,000 total, Cole and Livingston) as the band ceiling. Keep the final-day band below that total.
- Greek dead: Herodotus's 4,000 is an outer bound only. Use Wikipedia's 2,000 (whole battle) and Cole and Livingston's 4,500 (whole battle, incl. Phocians) as the envelope for the final-day band, scaled to day 3.
- Persian army size: Herodotus's millions are rejected. Modern range 120,000-300,000 total. The scenario's 26,000 is a day-3 subset and should not be compared directly.
- Herodotus's structure (Spartans fight at the narrows, Hydarnes' flank march, the Thebans' surrender, Kolonos stand) is accepted by Wikipedia's narrative and is kept.

## 3. Recommended edits

Edits to `checkpoints` (no file edits were made):

| Edit | checkpoint id | field | current | recommended | reason |
|---|---|---|---|---|---|
| E1 | greek_total | min | 1700 | 1500 | Wikipedia's 2,000 is whole-battle. Final-day share should be allowed below 1,700 |
| E2 | greek_total | max | 3300 | 3000 | Modern upper envelope is 4,500 whole-battle (C&L). 3,300 is above what is needed for a final-day band, and Herodotus's 4,000 must not be reached |
| E3 | greek_total | desc | "About 2,000 Greeks die in the final day" | "About 2,000 Greeks die in the battle, most on the final day (Wikipedia: probable loss 2,000 including days 1-2; C&L 4,500 of 7,000 incl. Phocians; Hdt 4,000 'probably too high')" | Wikipedia's 2,000 is not final-day only |
| E4 | persian_total | min | 800 | 300 | Modern whole-battle total is about 1,000 (C&L). Final-day share can be well below 1,000 |
| E5 | persian_total | max | 3500 | 1200 | Herodotus's 20,000 is inflated; modern total about 1,000. Ceiling just above the modern figure allows for uncertainty |
| E6 | persian_total | desc | "Persian dead 1,000-2,500 on the final day (sortie 500-1,500 + hillock 500-1,000)" | "Persian dead 300-1,200 on the final day; modern whole-battle total about 1,000 (C&L), Herodotus 20,000 inflated (Wikipedia)" | Sortie and hillock sub-bands alone exceed the modern whole-battle total |
| E7 | ratio | min | 0.5 | 0.2 | Modern Persian:Greek ratio is about 0.2-0.5 (1,000 vs 2,000-4,500). 0.5 is at the modern floor, not below it |
| E8 | ratio | max | 5.0 | 1.0 | 5:1 is Herodotus's ratio (20,000:4,000). Moderns give well under 1:1 |
| E9 | thebans_captured | max | 1.0 | 0.95 | Wikipedia: "a few were slain before their surrender was accepted" |
| E10 | thebans_captured | desc | Refers to a "thebans_yield min 0.9" in the JSON | Remove the reference (no such checkpoint exists). Cite Wikipedia's "most of whom reportedly surrendered" | Desc is stale |
| E11 | hydarnes_rear / script `move` (hydarnes, at 09:00) | at | "09:00" | "07:00" (judgement) | Wikipedia says Xerxes waited at dawn "to allow the Immortals sufficient time to descend the mountain" before advancing. The descent should start before the 09:00 attack. The exact time is a sim assumption and should be marked as one |
| E12 | spartans_sortie_wide_part, thespians, thebans, helots (league attack orders) | none | 08:50 | keep | Herodotus-based market-hour timing; Wikipedia silent |

Strength changes for commands:

- Spartans (300), Thespians (700), Thebans (400), Phocians (1,000), Immortals (10,000): no change. These match Herodotus as cited.
- Greek totals (5,700 at the pass): no change. Within Wikipedia's 5,200-7,700 range.
- Persian divisions (4 x 4,000 + Immortals 10,000 = 26,000): no change for the sim. Note in the scenario that this is a day-3 subset, not the invasion total (Wikipedia: 40,000-300,000).
- Helots (500): unverified. No Thermopylae helot figure was checked in this session. Verify against `docs/research/conduct/thermopylae.md` before keeping. If unsupported, reduce or mark as an assumption.
- Peloponnesians (2,800): the Arcadian count 1,120 likely includes Orchomenians (120). Confirm against the scenario's primary citation.
