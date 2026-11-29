# Cross-check: Gaugamela (1 October 331 BC) scenario vs modern scholarship

Scope: `scenarios/gaugamela.json` (unit sums, checkpoints, grading block) checked against the English Wikipedia article "Battle of Gaugamela" and against the primary-source figures recorded in `docs/research/conduct/gaugamela.md` and `docs/research/battles/thermopylae_gaugamela.md`. Wikipedia was read through a summarising fetch, so quoted wording should be re-checked against the article before it is cited in the sim. The Arrian Greek text was not read; Arrian figures below are as recorded in the repo briefs and as Wikipedia reports them.

Scenario sums were computed from the `oob` block (count x men, summed per side and per command).

## 1. Cross-check table

### 1a. Side and force-composition strengths

| Quantity | Scenario value / band | Wikipedia (modern) | Primary-source value | Agree? |
|---|---|---|---|---|
| Macedonian total | 40,500 | 47,000 (Green 2013) | Arrian 47,000 (7,000 cav + 40,000 inf) | **No**, sim is 14% low |
| Macedonian cavalry | 6,900 (Parmenion 3,300; Alexander 3,600) | 7,000 | Arrian 7,000 | Yes |
| Macedonian infantry, total | 33,600 | 31,000 heavy + 9,000 light = 40,000 | Arrian 40,000 | **No**, 16% low |
| Macedonian heavy infantry | 27,500 (phalangites 12,000, hoplites 12,500, hypaspists 3,000) | 31,000 | n/a | **No**, 11% low |
| Macedonian light infantry | 6,100 | 9,000 | n/a | **No**, 32% low |
| Persian total | 52,960 | "52,000+" (modern table); infobox 50,000 to 250,000 | Arrian 1,040,000; Diodorus 1,000,000; Curtius 245,000 | Yes at the floor only |
| Persian cavalry | 18,500 | 12,000 to 45,000 | Arrian 40,000; Diodorus 200,000; Curtius 45,000 | Yes (modern); ancient figures are not used |
| Persian infantry (incl. Greek mercs and Immortals) | 34,000 | "under 40,000 to 200,000" | Arrian 1,000,000; Diodorus 800,000; Curtius 200,000 | Borderline (just under the modern floor) |
| Scythed chariots | 200 (50 right, 50 centre, 100 left). Scenario `men` = 100 per 50 chariots, i.e. 2 crew per chariot | 200 | Arrian 200 (100 left, 50 right, 50 centre) | Yes |
| War elephants | 15 (men 60, i.e. 4 crew each) | 15 | Arrian 15 | Yes |
| Persian Immortals / Apple-bearers | 3,000 | 10,000 | n/a | **No** |
| Greek mercenary hoplites (Persian) | 3,000 | 8,000 to 10,000 | n/a | **No** |
| Bactrian, Arachosian and Persian horse (`per_bact`) | 4,700 (Bactrian 3,500) | Bactrian cavalry 1,000 to 2,000 | Arrian (via repo brief) about 1,000 Bactrians | **No** |
| Horse archers (Median/Parthian/Sacian, Scythian, Dahae) | 4,500 | Archers 1,500 | n/a | **No** (scope of "archers" unclear; check) |

### 1b. Command strengths (scenario computed; no modern or primary per-command figures exist)

| Command | Scenario total | Of which cavalry | Wikipedia | Primary | Agree? |
|---|---|---|---|---|---|
| mac_left (Parmenion) | 7,800 | 3,300 | none | none | n/a |
| mac_right (Alexander) | 8,100 | 3,600 | none | none | n/a |
| mac_phalanx | 10,500 | 0 | none | none | n/a |
| mac_second | 10,500 | 0 | none | none | n/a |
| mac_rear | 2,000 | 0 | none | none | n/a |
| mac_camp | 1,600 | 0 | none | none | n/a |
| per_right (Mazaeus) | 8,050 | 7,950 | none | none | n/a |
| per_centre (Darius) | 36,710 | 2,550 | none | none | n/a |
| per_left (Bessus) | 8,200 | 8,000 | none | none | n/a |

Sum check: Macedonian 40,500 and Persian 52,960 match the totals quoted in the scenario grading note.

### 1c. Casualties and ratios

| Checkpoint | Scenario band (resolved) | Wikipedia | Primary | Agree? |
|---|---|---|---|---|
| per_losses (side per, killed/losses) | min 0.2, max 0.7 = 10,592 to 37,072. Desc says "40,000-90,000" | Persian 40,000 to 90,000 (0.76 to 1.70 of 52,960) | Curtius 40,000 (0.755, inside gau_per_killed); Diodorus 90,000 (1.70, exceeds sim strength); Arrian "300,000 slain" (unverified, see note) | **No.** Band excludes the only usable figure (Curtius), and the desc contradicts the numbers |
| gau_per_killed (per, dead) | 0.7 to 0.9 = 37,072 to 47,664 | 40,000 to 90,000 | Curtius 40,000 inside; Diodorus and Arrian excluded | Yes for Curtius; Wikipedia range only partly inside |
| mac_losses (side mac, total losses) | max 0.06 = 2,430. Desc says "well under 5%" | 1,100 to 1,500 (2.7% to 3.7%) | Arrian ~100 inf + horses; Curtius 300; Diodorus 500 | Yes for the band; **desc says under 5%, band says 6%** |
| mac_losses_abs (dead) | 100 to 3,500. Desc says "100-1,500 dead (plus wounded)" | 1,100 to 1,500 | as above | Yes for the band; band max is 2x the desc |
| gau_mac_killed (men dead) | 0.002 to 0.01 = 81 to 405 men (horses excluded) | 1,100 to 1,500 total; infobox splits this as "1,000 cavalry and 100 to 500 infantry" | Arrian ~100 men (and >1,000 horses); Curtius 300 men; Diodorus 500 men (0.0123, excluded) | Partly. Wikipedia's "1,000 cavalry" is most likely horses (repo brief flags this); the band correctly excludes horses |
| ratio (Persian:Macedonian loss ratio) | 15 to 200. Desc says "25:1 to 80:1" | Derived from Wikipedia ranges: 40,000/1,500 = 27:1 up to 90,000/1,100 = 82:1 | Curtius 40,000 / Arrian ~100 men = 400:1 (outside, horses excluded); with 300 inf (Curtius) = 133:1 | Band is consistent with Wikipedia but wider than the desc; desc upper bound 80 excludes 82 |

### 1d. Timings

| Quantity | Scenario | Wikipedia | Primary | Agree? |
|---|---|---|---|---|
| Battle start / advance order | 06:30 (sunrise 05:55) | No clock time given | Arrian gives no clock times (scenario and repo agree) | Unsourced design choice |
| Scythian/left attack | 06:45 (or on 06:55 trigger) | Scythian cavalry opened the battle on the Persian left (order only) | Arrian: sequence only | Sequence yes; times unsourced |
| Wedge strikes Darius | 07:15 to 07:40 window | Wedge strikes the weakened centre (sequence only) | Arrian: sequence only | Sequence yes; times unsourced |
| Persian centre routs (darius_flees) | window 07:30 to 09:30 | No time | Arrian "first to turn and flee"; no time | Sequence yes; time unsourced |
| per_breaks (Persian army collapses) | window 07:30 to 10:30; desc "roughly 2-4 h after the advance began" | No time | none | **No.** 2 h to 4 h after 06:30 is 08:30 to 10:30, so the window start (07:30) contradicts the desc |
| Battle length | 6.0 h | Not given | none | Unsourced |
| Eclipse / rest before battle | not modelled | Lunar eclipse 20-21 Sept 331 BC; four days' rest | Wikipedia | Not modelled (fine) |

### 1e. Outcome and leaders

| Quantity | Scenario | Wikipedia | Primary | Agree? |
|---|---|---|---|---|
| Winner | mac_win (grade A) | Macedonian victory; "decisive victory for the League of Corinth" | Arrian: Macedonian victory | Yes |
| Darius flees first | darius_flees (A) | Darius "was the first to turn and flee" (Arrian) | Arrian 3.14; Curtius 4.16 (flight to Arbela) | Yes |
| Persian army collapses | per_breaks (A) | Implied by outcome | Arrian | Yes (timing disputed, see 1d) |
| Alexander survives | alexander_survives (B, never killed) | Not contradicted | Arrian: not killed | Yes |
| Alexander turns to Parmenion | script: Alexander engages Persian left, then wedge | "Alexander then turned to aid Parmenion on the left" | Arrian 3.14 | Yes |
| Bessus kills Darius later | not modelled | Stated | Arrian, Curtius | Not modelled (out of scope) |
| Macedonians take Persian camp | camp_zone (B) | Persian camp captured, 4,000 talents | Arrian | Yes |

## 2. Where primary sources are considered inflated or biased

Wikipedia's wording (as returned by the summary of the article's "Forces" and "Casualties" sections; re-verify the exact quotes):

- Bichler, on modern authors: "Their common ground is only that the excessively high numbers given in the ancient sources are of no use."
- Worthington says the figures from Diodorus, Plutarch and Curtius "are absurdly high numbers to show how hopelessly outnumbered Alexander's army was."
- Bichler notes that modern scholars generally accept Arrian's figures for Alexander's forces, but not for Darius's.
- Hans Delbrueck's estimate: Persian infantry "certainly not more than that of the Macedonians, and probably fewer."

Applied to this scenario:

- **Persian army size.** Arrian 1,040,000 and Diodorus 1,000,000 are not usable as bounds (the sim's whole Persian force is 52,960). Curtius 245,000 is above the modern range. The sim correctly uses modern figures (Wikipedia "52,000+"; repo brief 40k to 200k infantry, 12k to 45k cavalry). **Recommend** keeping modern bands and recording the ancient totals only as rejected.
- **Macedonian army size.** Arrian's 7,000 cavalry and 40,000 infantry are the most trusted figures (Bichler via Wikipedia). The sim's infantry total of 33,600 sits below Arrian and below the modern 40,000. **Recommend** the band for Macedonian infantry span 31,000 to 40,000 heavy-plus-light, and the sim sit inside it.
- **Persian dead.** Wikipedia's infobox gives 40,000 to 90,000 (Curtius 40,000; Diodorus 90,000). Diodorus's 90,000 exceeds the sim's whole army and is not usable. Curtius's 40,000 is the only usable figure and is inflated only moderately. Wikipedia gives no modern estimate for Persian losses. **Recommend** the per_losses band span roughly 50% to 90% of the sim's Persian strength, so that Curtius (75.5%) sits inside the band and the modest-estimate scenario is still covered.
- **Persian captured.** Wikipedia's infobox gives 300,000+ "captured" (Arrian). The repo brief reads Arrian's Greek as "about 300,000 slain", and flags this as unverified. Either reading exceeds the sim's strength, so **recommend** the sim not use any Arrian Persian count as a checkpoint, and note in the grading block that the wording is unverified.
- **Macedonian dead.** Wikipedia's infobox "1,000 cavalry and 100 to 500 infantry" is probably horses, not men. The repo brief (Chinnock's translation, not Greek-checked) reads Arrian as "about 100 men and more than 1,000 horses". Curtius (300 infantry) and Diodorus (500 infantry) are consistent with a few hundred men. **Recommend** that gau_mac_killed (men only) keep the horses excluded, and that the band include Diodorus's 500 (see 3).

## 3. Recommended edits

### 3a. Checkpoint edits

| checkpoint id | field | current | recommended | reason |
|---|---|---|---|---|
| per_losses | min / max | 0.2 / 0.7 | 0.5 / 0.9 | Current max 0.7 excludes Curtius's 40,000 (0.755), the only usable Persian count. Wikipedia gives no modern estimate, so the lower bound should be wider than 0.7. |
| per_losses | desc | "Persian losses 40,000-90,000 dead on modern strengths of ~55,000+ (G10)" | "Persian losses about 40,000 (Curtius) to a modest modern estimate; sim strength 52,960; Diodorus's 90,000 is not usable (exceeds strength)" | Desc numbers contradict the band (0.2 x 52,960 = 10,592; 0.7 x 52,960 = 37,072 are not 40,000 to 90,000). |
| per_breaks | from | "07:30" | "08:30" | Desc says "roughly 2-4 h after the advance began" from 06:30, which is 08:30 to 10:30. The window start at 07:30 is only 1 h. |
| per_breaks | grade | A | B | No primary or Wikipedia source gives a time, so an A grade on the window is not supported. |
| mac_losses | max | 0.06 | 0.05 | Desc says "well under 5%". Wikipedia 1,100 to 1,500 is 2.7% to 3.7%, inside 0.05 with room. |
| mac_losses_abs | max | 3500.0 | 1600.0 | Desc says 100 to 1,500 dead. Wikipedia total is 1,100 to 1,500. If wounded are meant to be included, keep the max and change the desc to say so. |
| gau_mac_killed | max | 0.01 | 0.0125 | Diodorus's 500 men (0.0123) is a documented primary figure. The current exclusion as "secondary attribution" is weak; Wikipedia lists it. Keeps men-only, horses still excluded. |
| ratio | min / max | 15 / 200 | 20 / 90 | Wikipedia ranges give about 27:1 to 82:1. Current band is wider than the desc (25:1 to 80:1), and the desc's upper bound 80 excludes 82. |
| ratio | desc | "25:1 to 80:1 band" | "20:1 to 90:1 band, from Wikipedia ranges 27:1 to 82:1 (Curtius and infobox)" | Align desc with the band and cite the derivation. |
| gau_per_killed | none | 0.7 / 0.9 | no change | Consistent with Curtius; keep C grade. |

### 3b. Strength edits (design decisions; not applied)

| Unit or side | Field | Current | Recommended | Reason |
|---|---|---|---|---|
| Macedonian army | total | 40,500 | 47,000 (or document 40,500 as a deliberate under-count) | Green 2013 modern total; Arrian's 40,000 infantry plus 7,000 cavalry. Current infantry (33,600) is below both. If raised, add about 3,500 heavy (to 31,000) and about 2,900 light (to 9,000) across the phalangite and light units, then recompute the loss-fraction bands in 3a. |
| per_greeks (Persian Greek mercenary hoplites) | count x men | 3 x 1000 = 3,000 | 3 x 1000 to 8 x 1000 (about 8,000) | Wikipedia modern estimate 8,000 to 10,000. Lower end suggested. |
| per_guard (Persian Immortals / Apple-bearers) | count x men | 3 x 1000 = 3,000 | 10 x 1000 = 10,000 | Wikipedia modern estimate 10,000. |
| per_bact (Bactrian horse and related) | Bactrian units | 5 x 700 = 3,500 Bactrian | about 1,400 Bactrian (2 x 700), keep Arachosian/Persian 1,200 | Wikipedia 1,000 to 2,000 Bactrian cavalry; repo's Arrian reading about 1,000 Bactrians. |
| per_scyth and per_med (horse archers) | archers | 4,500 | verify before change | Wikipedia "archers 1,500" may cover a narrower category. Do not change until the category is confirmed. |

Note on the Persian total: applying the Immortals and mercenary changes above would raise the Persian total from 52,960 to about 65,000, still inside the modern range (52,000+ floor, 250,000 upper). Either raise it deliberately or cut the levy or sparabara counts to keep 52,960. Persian loss bands are fractions, so they must be recomputed.

## Summary of main disagreements

1. **Persian losses band is internally wrong.** per_losses (0.2 to 0.7) excludes the only usable ancient figure (Curtius 40,000), and its desc quotes numbers the band does not produce. Fix to about 0.5 to 0.9.
2. **Macedonian army is under-sized.** 40,500 total and 33,600 infantry vs Green 47,000 and Arrian 40,000 infantry.
3. **Persian elite and mercenary units are under-sized.** Immortals 3,000 vs 10,000; Greek mercenaries 3,000 vs 8,000 to 10,000. Bactrian horse 3,500 is over the modern 1,000 to 2,000.
4. **per_breaks window contradicts its desc** (07:30 start vs 2 to 4 h after 06:30). Its grade A is not supported by any source for timing.
5. **Loss descs and bands disagree** for mac_losses (5% vs 6%), mac_losses_abs (1,500 vs 3,500) and ratio (80 vs 200).
6. **gau_mac_killed excludes Diodorus's 500** on a weak "secondary" rationale; the band should be widened to 0.0125.
7. **Arrian "300,000 slain" wording is unverified** (repo brief and Wikipedia's "captured" disagree). Do not cite it as a checkpoint until the Greek is checked.

Sources: https://en.wikipedia.org/wiki/Battle_of_Gaugamela (fetched via summary; 2 of 3 allowed fetches used); repo briefs `docs/research/conduct/gaugamela.md` and `docs/research/battles/thermopylae_gaugamela.md`.
