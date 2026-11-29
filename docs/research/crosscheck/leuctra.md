# Crosscheck: scenarios/leuctra.json vs Wikipedia "Battle of Leuctra"

Source checked: https://en.wikipedia.org/wiki/Battle_of_Leuctra (fetched once; the tool summary stopped at character 100,000 of 104,157, so the article's final section was not read).

## 1. Strength sums vs Wikipedia

Sums are taken from the `oob` block (count x men).

| Side | Unit group | Scenario | Wikipedia infobox | Wikipedia text / consensus |
|---|---|---|---|---|
| Boeotian | Theban column 3,700 + Sacred Band 300 + Boeotian centre/right 5 x 500 | 6,500 inf | 7,000 hoplites | Diodorus: "no more than 6,000" (later +1,500 inf); consensus ~7,000 |
| Boeotian | Boeotian cavalry 2 x 400 | 800 cav | 700 cav | consensus ~600 |
| Boeotian | total | 7,300 | 7,700 | matches `boeotian_losses` denominator 7,300 |
| Spartan | Lacedaemonian army 800 + 700 + 800 | 2,300 inf | (see below) | Xenophon's "Lacedaemonians" include perioeci |
| Spartan | Peloponnesian allies 7 x 1,000 | 7,000 inf | | |
| Spartan | Spartan total infantry | 9,300 inf | 10,000 hoplites | consensus 9,000-10,000 inf |
| Spartan | Lacedaemonian cav 2 x 500 | 1,000 cav | 1,000 cav | consensus 800-1,000 |
| Spartan | total | 10,300 | 11,000 | `spartan_losses` desc says "~11,000"; arithmetic in `spartan_side_dead` uses 10,300 |

Assessment:
- Spartan side is within the Wikipedia range, but the scenario is about 6% below the infobox total (10,300 vs 11,000). The internal text is inconsistent: `spartan_losses` quotes ~11,000 while `spartan_side_dead` divides by 10,300.
- Boeotian infantry (6,500) is about 7% below the infobox (7,000) and at the top of Diodorus's 6,000. Boeotian cavalry (800) is above the infobox (700) and consensus (600). The total of 7,300 is close to the infobox total of 7,700 but is not sourced as a sum.
- No oob change is recommended here. Changing the Boeotian figures would move the `boeotian_losses` denominators, so this should be a separate decision.

## 2. Checkpoints that disagree with Wikipedia or with their own desc

| id | Issue | Evidence |
|---|---|---|
| `spartan_losses` (A) | desc says "~11,000"; the oob sums to 10,300 | Wikipedia infobox 11,000; scenario sum 10,300 |
| `cleombrotus_falls` (A) | kind `leader_killed` is graded A and cites Xen. 6.4.13, but Xenophon says he was carried off alive | Wikipedia: "Xenophon says the mortally wounded Cleombrotus was carried off the field still alive ... The infobox nonetheless lists him as killed." Death is reported by Diodorus and the infobox. |
| `spartan_right_routs` (A) | Grade A on the whole army routing, citing Xen. 6.4.14 for a rout | Wikipedia: Xenophon says the right was "pushed back" and the army then retired; the rout is Diodorus. Grade overstated for a single-partisan-sourced rout. |
| `ratio` (B) | desc attributes "Diodorus 1,000+/300" to Diodorus | Wikipedia lists Diodorus's Spartan figure as 4,000+ (not 1,000+). The 1,000 figures are Plutarch, Pausanias and Xenophon. Band 3-25 still covers the sources, but the attribution is wrong. With Diodorus's 4,000+ against 300 the ratio is about 13:1. |
| `boeotian_losses` (A) | Grade A for a band (47 to ~300) that Wikipedia presents as two conflicting sources | Wikipedia: 300 (Diodorus) vs 47 (Pausanias); no preference stated. |
| `spartiate_losses` (B) band 0.40-0.75 vs `spartiates_dead` (B) band 0.50-0.65 | Two checkpoints for the same fact with different bands | Both cite Xen. 6.4.15 (400 of 700). Wikipedia confirms only that figure. |
| `lacedaemonian_losses` (B) band 0.30-0.60 vs `lacedaemonian_wing_dead` (B) band 0.36-0.50 (killed) | Duplicate fact, different bands | Same Xenophon figure (~1,000 of 2,300). |
| `spartan_allies_dead` (B) vs `allies_light` (B) | Duplicates (both max 0.04) | Wikipedia: Pausanias says the allies gave way; no figure given. |
| `boeotian_side_dead` (B) vs `boeotian_losses` / `boeotian_losses_floor` | Three overlapping checkpoints for Boeotian dead | Same 47-300 source range. |
| `allies_cross_trench` (B) | Trench crossing rests on Xenophon alone | Wikipedia does not mention a trench crossing. Keep, but note as single-source. |
| `spartan_cav_first` (B), `spartan_horse_falls_on_phalanx` (B) | Cavalry action rests on Xenophon alone | Wikipedia: "No other source mentions the peltast attack or a cavalry engagement." |
| `spartiates_break_window` (B) | 13:10-14:00 timing is design, not sourced | Wikipedia gives no clock times. |

Consistent with Wikipedia (no change): `boeotian_win`, `boeotian_army_holds`, `epaminondas_lives`, `boeotian_right_unbroken` (Diodorus says it withdrew gradually), `spartan_army_breaks` (Xenophon: left gave way after the right was pushed back), `allies_light`, `spartan_allies_dead` (Pausanias), `column_contact` and `band_contact` (Plutarch on Pelopidas striking before the phalanx extended).

Scenario grading note: it says "All four sources agree ... on the Spartan king's wing being broken". Wikipedia does not support this for Pausanias, who is quoted only on the disgrace of losing a king's body, and it says Cleombrotus's death is reported by Diodorus and the infobox rather than all four sources. The note should be reworded.

## 3. Recommended edits

| checkpoint id | field | old | new | reason |
|---|---|---|---|---|
| spartan_losses | desc | "~9-12% of ~11,000" | "~9-12% of ~10,300 (oob sum; Wikipedia infobox 11,000)" | desc disagrees with the oob sum |
| cleombrotus_falls | grade | A | B | Xenophon says carried off alive; Wikipedia infobox and Diodorus say killed |
| cleombrotus_falls | desc | "(Xen. 6.4.13; Diod. 15.55.5)" | "(Diod. 15.55.5; infobox. Xen. 6.4.13 says he was carried off alive)" | citation misattributes the death to Xenophon |
| spartan_right_routs | grade | A | B | rout is Diodorus; Xenophon says "pushed back" |
| ratio | desc | "Spartan:Boeotian dead ~3:1 (Diodorus 1,000+/300) to ~20:1 (Pausanias 1,000/47)" | "...~3:1 (Xenophon/Pausanias ~1,000 vs Diodorus 300) to ~20:1 (Pausanias 1,000/47); Diodorus's own 4,000+ gives ~13:1" | wrong source attribution |
| boeotian_losses | grade | A | B | sources conflict (47 vs 300); Wikipedia states no preference |
| spartiate_losses | min / max | 0.4 / 0.75 | 0.5 / 0.65, or remove in favour of spartiates_dead | duplicate with a looser band |
| lacedaemonian_losses | min / max | 0.3 / 0.6 | align with lacedaemonian_wing_dead (0.36 / 0.5), or remove | duplicate |
| allies_light | id | allies_light | remove (keep spartan_allies_dead) | duplicate |
| boeotian_side_dead | id | boeotian_side_dead | remove (keep boeotian_losses / floor) | duplicate |
| grading (top level) | note | "All four sources agree ... king's wing being broken" | "Diodorus and Xenophon agree on the king's wing giving way; Pausanias is cited only on the disgrace of losing a king's body. Cleombrotus's death is reported by Diodorus and the infobox; Xenophon says he survived the field." | source claims overstated |

## 4. Source-reliability notes (quoted from Wikipedia)

- Xenophon: "is the only contemporaneous one, is the most complete, and includes several details not found in any other source." Also: his account "consists of various reasons (some might say excuses) for the surprising Spartan defeat." Treat his cavalry, trench and right-wing details as single-source.
- Diodorus Siculus: the article cites Anderson (1970, p. 208) that many of his details "read like rhetorical commonplaces." The article credits him with the 4,000+ Spartan figure and the Spartan right being routed.
- Plutarch: the article gives no explicit reliability verdict. It notes his account is the only other source for Pelopidas's role, and that Delbrück's rejection of a flank attack rests on the claim that "nothing whatever is to be found in Plutarch" about one.
- Pausanias: no explicit verdict. The article says his Boeotian figure (47) is among the lowest and his account is brief.
- General: "the sources are problematic, their accounts are sometimes contradictory," and many details remain debated.

Note: the quotations come from a summarising fetch, so wording should be checked against the article before publication.
