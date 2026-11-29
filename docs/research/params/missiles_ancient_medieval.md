# Pre-gunpowder missile weapons: parameters for the battle simulator

Scope: longbow, composite bow, crossbow, sling, javelin/pilum, plumbatae. Covers range, rate of fire, ammunition, penetration, and psychological effect.

Method: web search and fetch only. Several primary texts (Perseus Herodotus 6.112, Perseus Anabasis/Plutarch pages, Jones and Bergman originals, Strickland & Hardy) could not be read directly. Figures below are either (a) quoted in a fetched page with the page's own citation, or (b) marked as uncited. Confidence reflects how well the number is sourced, not how plausible it is.

Confidence scale: H = primary or peer-reviewed figure confirmed in a fetched source; M = secondary-source figure with a named citation; L = uncited, anecdotal, or my prior estimate.

---

## 1. Recommended model values

| Weapon | Effective range | Max range | Rate of fire | Ammunition carried / resupply | Penetration notes | Confidence |
|---|---|---|---|---|---|---|
| English longbow (warbow, 80–160 lbf) | ~200 m (~220 yd) for armour-penetrating aimed fire; ~150–170 m for effective combat use (Rich 1574 via bowvsmusket.com) | ~330–360 m (replica 150 lbf: 328 m for 53.6 g arrow; 249.9 m for 95.9 g arrow); 345 yd longest Finsbury mark | Sustained: 6 aimed shots/min (heavy war bow, Strickland & Hardy 2005, p. 31). Burst: 10–12/min claimed, unverified | 60–72 arrows per archer (uncited); 24 arrows per sheaf (Wadge 2007 total, see section 3) | Penetrates mail at point-blank only with bodkins; plate rarely (see section 2) | Range M; sustained rate M; burst rate L; carried L-M |
| Composite bow, mounted (Parthian, Mongol, Turkic) | Not established from sources. Prior model: 100–150 m effective, flat-fire | Mongol claim of a 335-alds (536 m) shot is an uncited stele inscription; treat as an outlier | Not found in sources. Prior model: 8–12/min in short bursts, sustained ~6 | Carried by camel at Carrhae (secondary account); quantity not found | Penetration not quantified in sources | Range L; rate L; ammo L |
| Medieval crossbow (later steel prod, mechanical spanning) | Not established. Song Chinese crossbow: "pierce a tree at 140 paces" (Peers 1996, pp. 130–131), no metric conversion | Not established | 2 bolts/min for later European steel crossbows vs 12+ for a skilled archer (Hardy 1992, p. 75) | Not found | Crossbow impact ~200 J at point-blank (Williams, via acoup) | Range L; rate M; penetration M (from Williams, see section 2) |
| Sling (Balearic, Rhodian) | No figures found. Xenophon: Rhodian missile reaches "twice as far" as Persian slings (rhetorical comparison, not measured) | No figures found | No figures found | Lead glandes vs stones; weight not confirmed | None from sources | Range L; rate L |
| Javelin / pilum (thrown) | Effective 15–20 m (Wikipedia, "recent experiments", uncited) | ~33 m (same source, uncited) | One throw before contact, then melee (Caesar BG VII; Polybius for pilum) | Pilum 1–2.5 kg, shank ~600 mm, head ~279 mm (Vegetius I) | Shank bending/shield pinning claimed (Bishop & Coulston 2009; Bishop later disputes); see section 2 | Range M-L; throw count M |
| Plumbatae | Not researched | Not researched | Not researched | Not researched | Not researched | Not researched |

Notes on the table:
- Effective range for the longbow is not a single number. Aimed penetration against armour is short; area fire on massed infantry is longer. Use two values in the simulator if the model separates them.
- The 6/min sustained rate is the most sourced rate figure in this research. Burst figures (10–12) trace back to popular accounts and a forum thread, which argues the 10-a-minute claim may be a modern myth.
- Casualties per volley were not found in a usable source for any weapon.

---

## 2. Penetration vs armour

### Longbow, bodkin, and crossbow against mail, padding, and plate

- **Williams, *The Knight and the Blast Furnace* (2003):** as quoted by acoup.blog (Bret Devereaux, 2019). Mail rings split at about 80 J, were split enough at 100 J to penetrate the padded jack beneath, and failed utterly at 120 J. Williams's bows pulled about 80 lb, which the author says were not the hardest-hitting war bows. Straight-on arrowhead energy to defeat 2 mm of steel: ~175 J. Crossbow energy at the upper end: ~200 J, at point-blank only. Angled hits (45°) need about a third more energy. Source: https://acoup.blog/2019/06/21/collections-punching-through-some-armor-myths/ (fetched). Confidence M. Caveat: Williams's own text was not accessed. The acoup page cites him directly.
- **Peter Jones (1983/84):** a bodkin hitting 1 mm armour straight on, or within about 20°, usually penetrated significantly; wider angles almost never did. Plates were a rough substitute and were not worn over padding. Draw force not measured. Source as cited in medievalists.net and a secondary commentary (search snippets only; Jones's original paper not accessed). Confidence L-M. Note: Jones's name is not in the acoup text, and I did not find the exact title "Bows and arrows vs armour".
- **Experimental tests of arrows against mail and padding** (*Journal of Medieval Military History*, Cambridge Core, https://www.cambridge.org/core/books/abs/journal-of-medieval-military-history/experimental-tests-of-arrows-against-mail-and-padding/BEBF228DC18DB9A7F8CACE58AFAEA4C3): mail alone gave inadequate protection against moderate-strength bows; penetration to a potentially lethal depth occurred at almost every shot. With linen or linen-with-cotton-wadding undergarments, probability and depth were greatly reduced. Authors not confirmed in my results. Confidence M for the qualitative finding; no numeric values extracted.
- **Jones and Herbert-Davies (2022, EXARC Journal):** mail horse armour against arrows; 65 lb bow; 15 mm compressed woven linen under mail needed to keep penetration under 10 mm. Source: https://exarc.net/sites/default/files/2026-01/Evaluation%20of%20Mail%20Horse-Armour%20_%20The%20EXARC%20Journal.pdf (search snippet). Confidence M.
- **Plate:** the consensus across the sources is that longbow arrows rarely penetrate plate except straight-on at short range. Rogers (2008, pp. 110–113), as cited in the Agincourt Wikipedia article, says a longbow could penetrate a wrought iron breastplate at short range, and thinner limb armour at ~220 yd (200 m). Modern historians disagree. Acoup reports a high-poundage longbow shot into a steel breastplate at point-blank range left it "barely scratched" (no energy given). Confidence M for the direction; L for the exact numbers.
- **Steel vs iron:** Agincourt sources (Curry; Keegan 1976) argue that the shift from iron to steel plate reduced the longbow's effect on French men-at-arms. Confidence L-M.

### Mary Rose bows (draw weight and length)

- Robert Hardy's estimate for originals: 150–160 lbf at 30 in draw (670–710 N). Full range 100–185 lbf (440–820 N). Strickland & Hardy 2005, p. 17, as cited in the Wikipedia longbow page and in the Mary Rose Trust page.
- Mary Rose Trust page gives a lower suggested range: 65–175 lb, peak 110 lb.
- Bows tested to destruction: average 100 lbf (450 N) (Strickland & Hardy 2005, p. 17).
- Arrow length: 24–33 in (61–83 cm), average 30 in (76 cm) (Mary Rose Trust).
- Abigail Parkes (2024), *Standardised equipment or specialist groups? The role of archery aboard Mary Rose*, University of Southampton PhD thesis: lab testing of replicas and comparison to originals. Conclusions not extracted. https://eprints.soton.ac.uk/500151/1/2025.04.21_AccessibleThesisFINAL.pdf. Confidence M for existence; values not extracted.

### Composite bows and armour

- No penetration numbers for composite bows against mail or plate were found in the sources fetched. Carrhae accounts (Plutarch, *Crassus* 24–25) say arrows "fractured armour" and "tore their way through every covering alike, whether hard or soft" (Perrin Loeb translation, 1914, via Perseus/Lexundria search snippets). Confidence L (qualitative, literary).

### Thrown weapons vs shields

- Pilum shank bending: Bishop & Coulston (2009, pp. 50–51) first argued momentum bent the shank, pinning the shield. Later Bishop disputes this and says pila are "unlikely to bend under their own weight"; bending attributed to human removal attempts (Caesar's writings may describe this). Secci (2012, pp. 413–424) argues the pilum was designed to break rather than bend. Anglim et al. (2003, p. 9) describe a bent shank forcing the enemy to discard a pinned shield. Source: https://en.wikipedia.org/wiki/Pilum (fetched; pilum weight and length figures are uncited in the article). Confidence L for pinning as a routine effect; M that the debate exists.

---

## 3. Arcing indirect fire, accuracy with range, and wind

- **Arcing / indirect:** English longbow archers shot at high angles and long range to hit horses in the back or flank (Keegan 1976, pp. 92–96; cited in Agincourt Wikipedia). Confidence M.
- **Accuracy vs range on massed targets:** no quantified source found. Rich (1574) reports that after one week's training only 100 of 1,000 archers could shoot beyond 200 paces (~167 yd, 153 m), and 200 could not shoot beyond 180 paces (via bowvsmusket.com, as cited in the Wikipedia longbow page). This is about training and endurance, not accuracy per se. Confidence L-M.
- **Wind:** not researched. Gap.
- **Ammo arc / arrow weight:** Mary Rose replica: 53.6 g arrow flew 328 m; 95.9 g arrow flew 249.9 m (Strickland & Hardy 2005, p. 18). Heavier arrows have shorter range. Confidence M.

---

## 4. Slings and slingers

- **Xenophon, *Anabasis* 3.3.16–3.4.13** (as summarised in search snippets; Perseus fetch returned 502 and the Wikisource fetch returned 401): Cretan archers' range was shorter than the Persians'. The Rhodian sling reached "twice as far" as Persian slings, using lead bullets versus the Persians' fist-sized stones. Commentary warns this is rhetorical, not a measured range table. Confidence M for the tactical claim; L for any figure.
- **Balearic slingers:** Wikipedia (fetched) credits greater range and precision than the bow, citing Hannibal and Caesar. Lead/stone weights: Diodorus Siculus (8–40) quotes a sling stone of one mina (~21 oz, ~590 g). The article also says glandes could weigh "up to 500 g" (Contreras et al. 2006). No sling range in metres or yards was found in any source. Confidence L for range; M for weight ranges.
- Model suggestion (not sourced): sling effective range 100–150 m with stones; use the Rhodian "twice Persian sling" as a relative multiplier if the model compares slingers to Persian slingers.

---

## 5. Javelins and pila

- Pilum: weight 1–2.5 kg (Wikipedia, uncited); overall length ~2 m; iron shank ~600 mm long, ~7 mm diameter; head ~279 mm (11 in) per Vegetius I (via digitalattic.org). Confidence M for dimensions, L for weight.
- Throwing range: "recent experiments" put pila at ~33 m max; effective 15–20 m (uncited, Wikipedia). Confidence L-M.
- Usage: one throw before contact, then melee. Polybius (first written reference, *hyssoi*, Telamon 225 BC, Nijboer 1991). Caesar BG VII notes pila used as pikes. Plutarch *Life of Caesar* and *Life of Antony* 45.3 for hand-to-hand. Confidence M.

---

## 6. Psychological effect vs casualties

- **Agincourt:** the Wikipedia article (fetched) says no casualty figure is attributed to archers. The French total (~6,000 killed) is attributed to Curry (2006) and Sumption (2015) for the whole army. Horses were the main archery casualty (Keegan 1976). The monk of St Denis' "terrifying hail of arrow shot" is quoted without figures. Mortimer (2009, pp. 436–439) gives the French advance under "extreme longbow range (~300 yd, 270 m)". Sources disagree on how much archers contributed. Confidence M for "horses were main casualties"; L for every number.
- **Crécy:** searched; no quantified archer casualty source found. Gap.
- **Carrhae:** Plutarch (Perrin, 1914) describes arrows penetrating armour, barbed heads breaking off in wounds, and the Romans being unable to pull them out. Camel resupply of arrows is from secondary accounts. Confidence M for descriptions; L for any count.
- **Marathon:** Herodotus 6.112 (the run under Persian arrows). Not fetched; the Perseus page returned navigation only. Confidence L for any detail I did not verify.
- **Arrow-storm psychology:** the sources note that volumes of arrows slowed advances and hit horses, but none quantify morale effects. Model recommendation: treat arrow fire as casualty-producing against horses and unarmoured or poorly armoured troops, and as morale-producing for untrained troops, without a numeric morale term from these sources.

---

## 7. Rates, ammunition, and resupply (summary)

| Item | Value | Source | Confidence |
|---|---|---|---|
| Longbow sustained aimed rate | 6/min | Strickland & Hardy 2005, p. 31 | M |
| Longbow claimed burst rate | 10–12/min | Popular accounts; forum thread disputes | L |
| Longbow comparison (Rich 1574) | 8 longbow shots in the time of 5 musket shots | Rich 1574 via bowvsmusket.com | L-M |
| Longbow replica moving-target cycle | ~7 s draw-aim-loose | Soar et al. 2010, pp. 127–151 | M |
| Arrows per archer at battle | 60–72 | Uncited | L-M |
| Arrows per sheaf | 24 | Wadge 2007 (51,350 sheaves = 1,232,400 arrows, 1341–1359) | M |
| Later steel crossbow rate | 2 bolts/min | Hardy 1992, p. 75 | M |
| Skilled archer rate (contrast) | 12+/min | Hardy 1992, p. 75 | M |

Sheaf math for the simulator: 24 arrows at 6/min lasts 4 minutes; at 10–12/min, about 2 minutes. Archers at 60–72 arrows = 2.5–3 sheaves = roughly 10–12 minutes at 6/min.

---

## 8. Draw weights

| Bow | Draw weight | Source | Confidence |
|---|---|---|---|
| Mary Rose originals (estimated) | 150–160 lbf (670–710 N) at 30 in | Strickland & Hardy 2005, p. 17 | M |
| Mary Rose full range | 100–185 lbf (440–820 N) | Strickland & Hardy 2005, p. 17 | M |
| Mary Rose replicas | 100–185 lbf | Strickland & Hardy 2005, p. 17 | M |
| Mary Rose Trust suggested range | 65–175 lb, peak 110 | Mary Rose Trust | M |
| Surviving medieval bows | 61–92 lbf | Kaiser 1980 (Hedgeley Moor 61; Flodden 81–92; Mendlesham 79) | M |
| Medieval estimates, max | 80–110 lbf | Stayner; Paterson; Kaiser 1980 | M |
| Modern tests | 75–170 lbf | Bane 2006; Loades 2013; Soar et al. 2010; Strickland & Hardy 2005 | M |
| Han Chinese crossbow qualification | 76 kg (168 lb) | Loades 2018 | M |

---

## 9. Open gaps

- Jones's original "Bows and arrows vs armour" paper and Bergman's work were not located or read.
- Strickland & Hardy's Agincourt casualty and volley analysis was not accessed. Their 2005 book is the key source to check.
- Accuracy vs range, wind, and indirect-fire error were not quantified.
- Sling range in metres and rate of fire were not found.
- Composite bow ranges and draw weights for Parthian and Mongol bows were not found in fetched sources.
- Plumbatae were not researched.
- Herodotus 6.112 (Marathon) and Plutarch's full Carrhae text were not read directly.

---

## 10. Sources

- Wikipedia, English longbow: https://en.wikipedia.org/wiki/English_longbow (fetched)
- Wikipedia, Battle of Agincourt: https://en.wikipedia.org/wiki/Battle_of_Agincourt (fetched)
- Wikipedia, Balearic slinger: https://en.wikipedia.org/wiki/Balearic_slinger (fetched)
- Wikipedia, Pilum: https://en.wikipedia.org/wiki/Pilum (fetched)
- Wikipedia, Composite bow: https://en.wikipedia.org/wiki/Composite_bow (fetched)
- Wikipedia, Crossbow: https://en.wikipedia.org/wiki/Crossbow (fetched)
- acoup.blog, Punching Through Some Armor Myths (2019): https://acoup.blog/2019/06/21/collections-punching-through-some-armor-myths/ (fetched)
- Cambridge Core, Experimental tests of arrows against mail and padding (JMMH): https://www.cambridge.org/core/books/abs/journal-of-medieval-military-history/experimental-tests-of-arrows-against-mail-and-padding/BEBF228DC18DB9A7F8CACE58AFAEA4C3 (search)
- EXARC Journal, Evaluation of mail horse-armour (Jones & Herbert-Davies 2022): https://exarc.net/sites/default/files/2026-01/Evaluation%20of%20Mail%20Horse-Armour%20_%20The%20EXARC%20Journal.pdf (search)
- Mary Rose Trust, longbows and arrows: https://maryrose.org/discover/collections/the-weaponry-of-the-mary-rose/longbows-and-arrows/ (search)
- Parkes (2024), Mary Rose archery thesis: https://eprints.soton.ac.uk/500151 (search)
- Plutarch, Life of Crassus 24–25, Perrin Loeb translation (1914): https://cts.perseids.org/read/greekLit/tlg0007/tlg039/perseus-eng2/24.1-25.1 (search snippet)
- Xenophon, Anabasis 3.3.16–3.4.13: https://cts.perseids.org/read/greekLit/tlg0032/tlg006/perseus-eng2/3.3.16-3.4.13 (search snippet; fetch returned 502)
- Strickland & Hardy (2005), *From Hastings to the Mary Rose: The Great Warbow* (cited, not accessed)
- Williams (2003), *The Knight and the Blast Furnace* (cited via acoup, not accessed)
- Rich (1574) via bowvsmusket.com (cited via Wikipedia)
- Hardy (1992), crossbow rate (cited via Wikipedia)
- Wadge (2007), sheaf totals (cited via Wikipedia)
- Peers (1996), Song crossbow (cited via Wikipedia)
- Rogers (2008), Mortimer (2009), Keegan (1976), Curry (2006), Sumption (2015) (cited via Agincourt Wikipedia; not accessed)
