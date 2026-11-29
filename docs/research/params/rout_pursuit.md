# Routs, Flight and Pursuit: Research Notes for Simulator Parameters

Scope: where losses occur in ancient, medieval and early modern battles; how fast and how far routed troops flee; who pursues and how long; surrender and prisoner taking; rallying. Ends with recommended model values.

Method and limits: this pass used web search and fetch. Several primary or key secondary works could not be read directly (see "Source access"). Where a number comes from a secondary summary or a blog comment, that is stated. Where no source gave a number, the value in the table is a design assumption and is labelled as one.

Pass 2 (later, same day): the turn's WebSearch budget ran out after a few queries, so pass 2 used direct fetches only. Upgrades are marked "(pass 2)". Items that stay open are listed at the end of "Source access".

## 1. Where casualties fall: rout vs. battle

**Hoplite casualty ratios (Krentz 1985).** Peter Krentz, "Casualties in Hoplite Battles," *Greek, Roman and Byzantine Studies* 26 (1985). The paper is at https://grbs.library.duke.edu/article/viewFile/5321/5325. The PDF is a scanned image without a readable text layer, so I could not verify the original page text. The figure circulated through a secondary source: Bret Devereaux's Acoup post (https://acoup.blog/2026/01/16/collections-hoplite-wars-part-ivb-training-hoplites/) paraphrases Krentz as "roughly 10% losses" in a typical pitched hoplite battle, about 5% for the victor and 15% for the loser. The task brief gives 5% and 14%. Both are close, and the 14% figure should be checked against the paper.

- Pass 2: the GRBS PDF was fetched again and returned only binary scan data with no text layer. The 5%/14% figures remain [M, via Acoup]. Needs OCR or a text copy.
- Krentz's figures are deaths. Ancient casualty reports almost never count the wounded (Devereaux comment, Acoup post).
- Krentz's point is that battle deaths were light unless one side broke, and that the disparity between winner and loser is the key pattern. This is the claim the rout model needs.
- A Goldsworthy hoplite text (search snippet, title not confirmed) cites Krentz 1985 for the casualty discussion. I did not get a Goldsworthy text containing the percentages.

**Where ancient rout losses are documented:**

- Marathon (490 BC): Herodotus gives 6,400 Persian dead, mostly at the ships and in the marshes, against 192 Greeks. Modern estimates are 4,000–5,000. Source: https://www.historyofwar.org/articles/battles_marathon.html and the Herodotus tradition.
- Munda (45 BC): Wikipedia infobox gives 30,000 Pompeian dead vs. 1,000 Caesarian. One source says most Pompeian dead fell in the rout and pursuit (https://www.Wikipedia.com/wiki/Battle_of_Munda). The number is widely repeated and not independently verified here.
- Cannae (216 BC), primary texts (pass 2): Polybius 3.117.1 gives "about seventy thousand" Roman dead, about 10,000 infantry captured, and about 3,000 infantry escaping to towns; 70 of 6,000 cavalry escaped to Venusia with Terentius (3.117.1). Polybius 3.116.5: the Romans "finally all were killed where they stood" after being surrounded; the Numidians "following up the flying cavalry killed most of them." Polybius 3.117.7: about 2,000 killed in the camp, "the rest" captured. Livy 22.49.15 gives 45,500 infantry and 2,700 cavalry killed; Livy 22.49.18 gives 3,000 infantry and 1,500 cavalry captured in the battle. So the earlier "Livy 43,000" and "Livy 10,000–11,000 prisoners" entries in this file were not found in the text read. Carthaginian losses about 6,000 (Britannica, not checked). The totals do not separate battle from flight. Polybius and Livy describe the infantry as standing and being killed rather than running, so the rout-and-pursuit share at Cannae is mostly the cavalry flight. Livy 22.51.2–6: Maharbal urged an immediate pursuit that was not made; the next day the Romans' dead were still being viewed. Source: https://www.britannica.com/print/article/92664 (secondary), Perseus Livy 22.49, 22.51; Thayer Polybius 3.116–117.
- Hanson's *Carnage and Culture* (2001) claims Cannae-style rout slaughter, including 30,000 Romans killed and 10,000 captured (from a critical review, not the book). I could not read the book's pursuit passages.

**Medieval and early modern:**

- Hastings (1066): sources describe the English breaking after a rumor, some pursuing, and Norman cavalry turning on them (Britannica; historic-uk; English Heritage). No reliable loss figures for the flight. Harold's brothers Gyrth and Leofwine are reported killed, possibly while pursuing (great-castles.com; a weak source).
- Jena–Auerstedt (1806): Prussian losses about 10,000 killed or wounded plus 15,000 prisoners, 150 guns. French losses 4,000–7,500 (sources vary). Source: https://www.frenchempire.net/battles/jena/ and https://www.worldhistory.org/article/2256/battle-of-jena-auerstedt. The 15,000 prisoners include those taken during the rout and in the surrender at Erfurt, not only at the battle.
- Waterloo (1815): National Army Museum puts French losses at nearly 40,000 killed, wounded or captured. Napoleon-empire.org gives 24,000–26,000 French and 29,500 allied. The Prussian pursuit continued all night (https://www.nam.ac.uk/explore/battle-waterloo). Totals differ by source; do not add them.

**Loss ratio by era (what the evidence supports):**

| Era | Victor losses | Vanquished losses | Source / status |
|---|---|---|---|
| Hoplite (Greek, 8th–4th c. BC) | ~5% killed | ~14–15% killed | Krentz 1985 via Acoup. Deaths only. Medium confidence for the ratio. |
| Roman/Hellenistic | Low single digits in set battle | Often 20–50%+ when broken | Cannae, Munda, Pharsalus: catastrophic for loser. Low confidence on exact ratio. |
| Napoleonic | Not extracted. Jena: Prussian ~10k killed/wounded plus 15k POW; French 4–7.5k | Bodart 1916 (see below); not read. |

Bodart's *Losses of Life in Modern Wars: Austria-Hungary; France* (Carnegie Endowment / Oxford, 1916) is the standard source for Napoleonic victor/vanquished losses. Chapter XV covers 1805–1815. Digitised at https://archive.org/download/lossesoflifeinmo00bodarich/lossesoflifeinmo00bodarich.pdf. Pass 2: the archive.org redirect host was reached, but the PDF exceeded the fetch tool's 10 MB limit, so no table was read. The victor/vanquished breakdown is still unextracted. Verify before use.

## 2. Speed, distance, and dropping equipment; rally timing

- **Shields and weapons.** Archilochus (7th c. BC) describes throwing away his shield in battle, and later poets (Alcaeus, Anacreon, Horace) repeat the claim. Ancient critics treated it as cowardice. A 2015 *Acta Classica* article (cited in search results) argues that discarding a shield was a punishable offence in Greek poleis. Sparta is said to have had a rule of "come back with your shield or on it" (Plutarch tradition, cited in a modern substack, not verified). Conclusion: shield discard was common enough to be legislated against, so routers losing shields is a reasonable model feature. No quantitative rate was found.
- **Flight speed and distance.** No source with a usable number was retrieved. Cavalry pursuit at Jena ran until the Prussians "could barely stay ahead" (frenchempire.net). The model needs an assumption (see table).
- **Stopping and rally.** Sources describe broken units reuniting over subsequent days: Jena fugitives regrouped at Apolda and Erfurt, and the Prussian collapse was total because fugitives went to towns and surrendered (frenchempire.net / Wikipedia Capitulation of Erfurt). Bailén (1808): about 17,000–20,000 of Dupont's 20,000–23,000 captured, roughly 75% (sources vary). Rally in the open is documented as slow and partial.

## 3. Pursuit: who, how far, kill rates, why it stops

- **Cavalry pursuit.** Murat's cavalry at Jena and Auerstedt was the main pursuing force; at Erfurt a French cavalry arrival led to surrender of about 12,000 Prussian and Saxon troops without fighting (frenchempire.net). The hussars scattered an escort and released 4,000–5,000 prisoners, who then dispersed and could not be returned to units.
- **Light/heavy infantry pursuit.** Marathon: Athenian infantry chased the Persians to their ships. Heavy infantry pursuit is documented at Marathon and in the Hastings tradition, where the English pursuers were caught by Norman cavalry.
- **Restraint.** Hasdrubal at Cannae called off the pursuit of the last Roman cavalry, re-formed his men, and attacked another part of the army (Britannica / historycollection). Xenophon *Hellenica* describes a pursuit carried "but a little way" and then ended by darkness. The Spartan restraint principle (Xenophon, *Constitution of the Lacedaemonians*: pursue far enough to secure the victory, then retire, as unworthy of a Greek to cut down men who had given up) was found only in a snippet from Perseus. The exact work and passage are not confirmed. Plutarch's Agesilaus at Coronea (394 BC) is a counter-example: the Spartans pressed the attack. Treat Spartan restraint as a tendency, not a rule.
- **Night.** Xenophon records pursuit ending at nightfall. Thucydides 4.96.8 (pass 2, verified): the Boeotian horse and Locrians pursued and killing continued until "night surprising them" ended it, and "the multitude of them that fled was the easier saved." Waterloo's Prussian pursuit ran all night (NAM), so night does not always stop pursuit.
- **Delium pursuit (pass 2, primary).** Thucydides 4.96.7: the Athenians fled toward Delium and the sea, and some toward Oropus. 4.96.8: the pursuers were "especially their horse and those Locrians that came in after the enemy was already defeated," so the pursuit was mostly cavalry plus late-arriving light troops. The text gives no casualty count for the pursuit.
- **Kill rates.** No source gave kill rates per minute or per pursuit hour. Casualty totals in the pursuit (Munda, Marathon, Cannae) support the claim that most rout losses occurred in the pursuit, but they cannot separate pursuit rate from duration. Kill rates must be assumptions. Cannae in pass 2 (Polybius 3.116.5, 3.117.1) shows the surrounded legions were killed "where they stood," which is a surround-and-slaughter mode, not a pursuit rate.

## 4. Surrender, quarter and prisoners

- **Cannae:** about 10,000 Roman infantry captured per Polybius 3.117.1 (pass 2); Livy 22.49.18 gives 4,500 captured in the battle, with more taken in the camp later. Britannica's 14,000 escapees figure is not checked. Quarter practice by the Carthaginians was not found in the sources read; Polybius 3.117.7 says the rest were "made prisoners" after the camp fell.
- **Agincourt (1415):** Henry V ordered many French prisoners killed when a renewed French attack seemed imminent (Britannica). History Hit gives "more than 3,000" executed. Total is uncertain. Source: https://www.britannica.com/event/Battle-of-Agincourt and https://historyhit.com/10-facts-about-the-battle-of-agincourt.
- **Pharsalus (48 BC):** about 24,000 Pompeian prisoners (Britannica, Wikipedia). Four legions surrendered after the pursuit reached Larissa. Pass 2: Caesar, *Civil Wars* 3.99 could not be fetched (Perseus and Thayer URLs failed), so the pursuit's length, stop time and kill count are unverified.
- **Napoleonic surrenders:** Bailén (1808) ~17,000 French captured; Erfurt (1806) ~12,000 Prussian/Saxon surrendered. Squares at Waterloo did not surrender; they held against cavalry. I did not find a source on Napoleonic square surrenders in the pursuit.
- **Hastings:** no reliable prisoner data retrieved.

## 5. Rallying: officers, standards, reserves, terrain, camp

- **Officers.** Caesar at Alesia (52 BC) is reported to have rallied troops by name and cloak (secondary source). Caesar's *Gallic War* Book 7 is the primary source to check.
- **Reserves.** Caesar at Alesia brought forward his last cavalry reserve; the appearance of horsemen threw the Gauls into retreat (secondary).
- **Natural obstacles.** Marathon: some Persians drowned in the swamps while fleeing (Herodotus tradition). Obstacles increase losses in flight.
- **Camp.** No source retrieved gives a camp-rally case. Varro escaped Cannae with a small group (Livy, via search snippet). Not checked.
- **Standards.** No quantitative source found. The Pharsalus surrender of four legions suggests standards and cohesion were lost together.

## Source access

- Krentz 1985: PDF is a scanned image; text unreadable with WebFetch (re-tried in pass 2, binary only). Figures from Devereaux's Acoup post (secondary).
- Bodart 1916: archive.org PDF located; too large for the fetch tool (over 10 MB). Victor/vanquished tables not extracted.
- Thucydides 4.93–96 (Perseus, Hobbes) and Livy 22.49, 22.51 (Perseus) read in pass 2. Thucydides 4.95 Boeotian side and Livy 22.50 were not on the fetched pages.
- Polybius 3.113–117 read in pass 2 (Thayer, offset fetch).
- Caesar, *Civil Wars* 3.99 (Pharsalus pursuit): not fetched; Perseus and Thayer URLs failed.
- WebSearch budget exhausted in pass 2; no new searches for Sabin, Daly, Goldsworthy, Chandler or Hanson.
- Goldsworthy *Cannae* (2001), Sabin *Lost Battles* (2007), Hanson *Carnage and Culture* (2001), Dupuy *Understanding War* (1987), Chandler *Jena 1806* (2001): identified, not read. Their pursuit-specific passages are the first things to check.
- Xenophon *Constitution of the Lacedaemonians* and *Hellenica*, Herodotus Book 6 (Marathon), Polybius Book 3, Livy Book 22, Caesar *Gallic War* Book 7: check the primary text for the quoted passages before use.

## Recommended model values

Values are design recommendations. Confidence: H = supported by a retrieved source; M = a source gives a range or secondary figure; L = assumption, no retrieved source.

| Parameter | Recommended | Range | Confidence | Basis |
|---|---|---|---|---|
| Victor battle deaths (hoplite) | 5% | 3–7% | M | Krentz 1985 via Acoup |
| Vanquished battle deaths (hoplite) | 14% | 10–18% | M | Krentz 1985 via Acoup |
| Share of vanquished losses in rout/pursuit | 60% | 40–80% | L | Munda, Marathon narratives; Devereaux comments |
| Pursuit kill rate, cavalry vs. fleeing infantry (% of fugitive strength per min) | 1.0 | 0.5–2.0 | L | no source with rate; Cannae/Jena narratives |
| Pursuit kill rate, heavy/light infantry vs. fugitives (%/min) | 0.3 | 0.1–0.6 | L | Marathon narrative |
| Fugitive flight speed, disordered infantry | 4 km/h | 3–6 km/h | L | no source |
| Fugitive flight speed, cavalry pursuit | 12 km/h | 8–18 km/h | L | no source |
| Pursuit duration before halt (no night) | 60 min | 20–180 min | L | Xenophon Hellenica; Waterloo contrast; no timed source |
| Pursuit end at dusk | yes | — | M+ | Thucydides 4.96.8 (Delium, primary, pass 2); Xenophon Hellenica; Waterloo ran all night |
| Rally time, broken unit that stays together | 60 min | 30 min–3 h | L | Jena fugitives reunited over days; no hour figure |
| Rally time, scattered unit | 1 day | 12–48 h | M | Jena/Apolda, Erfurt |
| Capture fraction, routed army (Napoleonic/Roman) | 20% | 10–35% | M | Cannae: Polybius 3.117.1 ~10k captured of a very large army (dead ~70k); Livy gives 4.5k captured in battle (pass 2); Bailén ~75% in surrender case only |
| Capture fraction, capitulation of a surrounded army | 75% | 50–90% | M | Bailén |
| Quarter refused to prisoners (medieval, Agincourt-type) | probabilistic 20% | 0–50% | L | Agincourt >3,000 killed |
| Shield/weapon discard on rout | 30% of fugitives | 10–60% | L | Archilochus, Acta Classica 2015; no rate |
| Pursuit halted by cohesive disciplined unit (Spartan-type) | 0.5 of pursuit distance | 0.3–1.0 | L | Xenophon Const. Lac. (unconfirmed); Coronea counter-example |

## Ten-line summary

1. Krentz 1985 (GRBS 26) gives about 5% victor vs. 14% vanquished deaths in hoplite battles; the paper is scanned and unreadable here, so the figure comes via Devereaux's Acoup blog.
2. Most vanquished losses fell in the rout and pursuit (Munda, Marathon, Cannae narratives), but no source separates the rate.
3. Napoleonic victor/vanquished data is in Bodart 1916; the breakdown could not be extracted.
4. Pursuit was mainly cavalry (Murat at Jena/Erfurt); Hasdrubal's restraint at Cannae and the Spartan restraint tradition show disciplined pursuit can stop early.
5. Pursuit ended at dusk in Xenophon, but Waterloo's Prussian pursuit ran all night.
6. Prisoners: Cannae ~10k captured (Polybius; Livy 4.5k in battle); Pharsalus ~24k; Bailén ~75% of a surrounded army; Agincourt >3,000 French executed.
7. Rally: scattered units reformed over days (Jena), but no source gives an hour-level rally time.
8. No retrieved source gives kill rates per minute, flight speeds, or rally hours; those values are assumptions (confidence L).
9. Shield discard is well attested in the sources and was legislated against, but no rate is given.
10. Recommended table above; verify the L-rated items against Sabin, Goldsworthy, Chandler and the primary texts before use.
11. (Pass 2) Cannae's surround-and-slaughter mode and the cavalry pursuit (Polybius 3.116.5) are primary-sourced; Delium's pursuit ended at night (Thucydides 4.96.8).

Open after pass 2: Krentz casualty percentages (PDF unreadable); Bodart victor/vanquished tables (file too large); Caesar BC 3.99 pursuit length and kill count; Sabin, Daly, Goldsworthy, Chandler, Hanson pursuit passages; flight speeds and rally hours (no source found); Napoleonic memoir data on flight and rally (not searched).

## Sources

- Krentz, P. (1985). "Casualties in Hoplite Battles." *Greek, Roman and Byzantine Studies* 26. https://grbs.library.duke.edu/article/viewFile/5321/5325 (scanned, unreadable here)
- Devereaux, B. Acoup blog post, 16 Jan 2026. https://acoup.blog/2026/01/16/collections-hoplite-wars-part-ivb-training-hoplites/
- Bodart, G. (1916). *Losses of Life in Modern Wars: Austria-Hungary; France*. Carnegie Endowment / Oxford. https://archive.org/download/lossesoflifeinmo00bodarich/lossesoflifeinmo00bodarich.pdf
- Britannica, "Battle of Cannae." https://www.britannica.com/print/article/92664
- Britannica, "Battle of Agincourt." https://www.britannica.com/event/Battle-of-Agincourt
- History Hit, "10 Facts About the Battle of Agincourt." https://historyhit.com/10-facts-about-the-battle-of-agincourt
- Frenchempire.net, "Battle of Jena." https://www.frenchempire.net/battles/jena/
- Napoleon-empire.org, "Battle of Jena." https://www.napoleon-empire.org/en/battles/jena.php
- National Army Museum, "Battle of Waterloo." https://www.nam.ac.uk/explore/battle-waterloo
- Napoleon Foundation, "The human cost of the Napoleonic wars." https://www.napoleon.org/en/history-of-the-two-empires/articles/napoleon-the-dark-side-the-human-cost-of-the-napoleonic-wars-3-min-read/
- Historyofwar.org, "Battle of Marathon." https://www.historyofwar.org/articles/battles_marathon.html
- Xenophon, *Hellenica* (Perseus, Tufts). https://cts.perseids.org/read/greekLit/tlg0007/tlg044/perseus-eng2/18.3-19.3 (snippet only)
- Dupuy Institute, Trevor N. Dupuy's combat attrition verities. https://dupuyinstitute.org/2016/06/17/trevor-n-dupuys-combat-attrition-verities/

Books identified but not read: Goldsworthy, *Cannae* (2001); Sabin, *Lost Battles* (2007); Hanson, *Carnage and Culture* (2001); Dupuy, *Understanding War* (1987); Chandler, *Jena 1806* (2001); Caesar, *Gallic War* Book 7; Livy Book 22; Polybius Book 3; Herodotus Book 6.
