# Battles of Thermopylae (480 BC) and Gaugamela (331 BC): Simulator Validation Research

Research status: partial. Primary-text figures are taken from secondary summaries fetched during this session (Wikipedia, Livius, worldhistory.org, Britannica excerpts). Items marked **[UNVERIFIED]** need checking against the primary text or a scholarly monograph before being used as hard assertions.

---

## Part A: Battle of Thermopylae (480 BC)

### A1. Sources and reliability

| Source | Type | Notes |
|---|---|---|
| Herodotus, *Histories* 7.174–239 | Primary, ~50 years after event | Main narrative. Gives Persian total of 2,641,610 fighting men (7.60, 7.186) plus equal support staff. Greek contingent list (7.202–203). Ephialtes story (7.213–214). Inflated Persian numbers are generally rejected. |
| Diodorus Siculus 11.4–11 | Primary-derived, ~400 years later | Uses Ephporus. Greek contingents differ (Malians 1,000; Phocians 1,000; Locrians 1,000). Hydarnes flanking force 20,000. |
| Simonides epigram (quoted by Herodotus 7.228) | Contemporary-ish inscription | Records 4,000 Peloponnesians against 3 million. Not a casualty count. |
| Ctesias (via Photius) | Secondary, Persian-court physician | Claims first Persian wave "cut to ribbons". Low reliability. |
| Plutarch, *Moralia* (Sayings / Herodotus critique) | Later | Attacks Herodotus; not a battle narrative. |
| Modern: Paul Cartledge, *Thermopylae: The Battle That Changed the World* (2006); Lazenby (1993, *Defence of Greece*); N.G.L. Hammond (*Historical Geography*/*Historia* papers); Pritchett (*Greek State at War*); Cawkwell; Green | Scholarly | Cartledge and Lazenby are the most cited secondary works in the fetched material. Not all bibliographic details were retrieved. |
| Cole & Livingston (modern popular/analysis) | Modern | Persian dead ~1,000; Greek casualties ~4,500 of 7,000 including Phocians (as summarized). |

**Conflicts to flag:**
- Persian army: Herodotus 2.64M fighting men (+ equal support); Simonides 4M; Ctesias 800k; modern 40k–300k (von Fischer 40k, Hans 65k, scholarly range 120k–300k).
- Greek strength: Herodotus ~5,200 (6,100 with Locrians uncounted), ~7,000 used by many moderns; Diodorus 7,400–7,700; Pausanias implies ~11,200 with 6,000 Locrians.
- Date: 480 BC is conventionally August; sources cited range 21–23 July, 20 August, 8–10 September (Wikipedia). Livius proposes lunar-based night of 17–19 September. **[UNVERIFIED]** Treat as a range; the simulator should not depend on the calendar date.

### A2. Order of battle

**Greek (Hellenic League) at the Hot Gates, as Herodotus 7.202–203 lists:**

| Contingent | Herodotus | Diodorus | Notes |
|---|---|---|---|
| Spartan hoplites (Spartiates) | 300 | 300 | Leonidas; each with helot attendants |
| Perioeci / helots accompanying Spartans | ~900–1,000 | 700–1,000 | Light-armed support; equipment disparity vs Spartan hoplites |
| Tegeans | 500 | (in Peloponnesian total) | |
| Mantineans | 500 | (in Peloponnesian total) | |
| Arcadian Orchomenos | 120 | | |
| Other Arcadians | 1,000 | | |
| Corinthians | 400 | | |
| Phliasians | 200 | | |
| Mycenaeans | 80 | | |
| Peloponnesian total | 3,100 (4,000 with extras) | 4,000–4,300 | |
| Thespians | 700 | | Remained to the end |
| Thebans | 400 | 400 | Surrendered on day 3 |
| Phocians | 1,000 | 1,000 | Guarded the mountain path |
| Opuntian Locrians | "all they had" | 1,000 | Pausanias: 6,000 |
| Malians | | 1,000 | Diodorus only |

Modern working figure: ~7,000 Greeks total at the start (Herodotus 5,200 + 1,000 Spartans/perioeci + 900 helots, per one summary). Final day: ~3,000 remained (300 Spartans, 700 Thespians, 400 Thebans, up to 900 helots, 1,000 Phocians; the Phocian contingent was on the path, so the final-stand count is ~2,000 with Leonidas).

**Persian (Herodotus 7.61–100, 7.210–212):**
- Main host: total 2,641,610 fighting men (Herodotus); modern 120k–300k, with a central scholarly estimate near 100k–150k for the army actually at the Pass.
- Medes and Cissians (Herodotus 7.210): ~10,000 on day 1 (Livius says Median and Elamite contingents; **[UNVERIFIED]** which contingents attacked on day 1 varies by source).
- Archers: ~5,000 (initial barrage, failed).
- Waves of ~10,000 on day 1 and day 2 (Wikipedia).
- Immortals: 10,000 (Herodotus 7.83; Wikipedia), commanded by Hydarnes (flanking column on night 2, 20,000 per Diodorus).
- Equipment: Persian light infantry with wicker shields and short spears, Medes/Cissians light-to-medium, Immortals with wicker shields, spear, bow, and short sword; heavy cavalry not usable in the narrow Pass.
- Commanders: Xerxes (overall), Mardonius (ground commander per Herodotus), Hydarnes (Immortals and flank), Ephialtes (guide, Trachinian Greek).

**Equipment and quality:**
- Greek hoplites: bronze cuirass, bronze helmet, greaves, hoplon, 2.4 m dory. Discipline: shield-wall (phalanx) with depth ~8 (Herodotus 7.224 states Spartan rotation).
- Persian forces: largely lighter infantry and archers; Immortals the only Persian unit with consistent heavy-ish protection.

### A3. Terrain (approximate dimensions)

- **Pass width**: Recent core sampling and geoarchaeology: pass width about 100 m (Wikipedia citing core data). Historical literature and the Journal of Field Archaeology study describe three narrow points: the Middle Gate is the widest of the three, with West and East Gates much narrower (West Gate and East Gate figures not retrieved; the 15 m narrowest figure in the brief is **[UNVERIFIED]**). Use **15–100 m** as the sim range, with the Middle Gate at the upper end of this range.
- **Middle Gate**: The site of the day 1–2 fighting, where the Greek wall was built. Exact dimensions not retrieved **[UNVERIFIED]**.
- **Phocian Wall**: A 2026 report (protothema.gr) states ~100 m length, zigzag layout following the hill's contours, preserved at low level. Located on the hill above the Middle Gate; the Greeks rebuilt or repaired it. Use ~100 m, height unknown.
- **Coastline**: In 480 BC the sea lay on the north side of the road, adjacent to the Middle Gate; sedimentation has moved the coast several km inland (Wikipedia). One source claims 3–5 miles over 2,500 years **[UNVERIFIED]**.
- **Anopaea path**: Runs along the ridge of Mt. Anopaea behind the flanking cliffs; branches toward Phocis and down to the Malian Gulf at Alpenus (Wikipedia). Traversed overnight on night 2 by Hydarnes's ~20,000 (Diodorus) under Ephialtes' guidance. Length not retrieved **[UNVERIFIED]**. The Historia 2019 article argues the path could be found without a traitor (Livius, doubtful of Ephialtes).
- **Kolonos hill**: The final stand location. Marinatos (1939) found Persian arrowheads there, consistent with an arrow-fire end-game.

**Coordinates**: approximately 38.80°N, 22.54°E **[UNVERIFIED]**.

### A4. Timeline (day-by-day)

- **Preparation**: Xerxes waited four days to coordinate with the naval battle at Artemisium (Livius).
- **Day 1**: Persians sighted; Medes/Cissians (~10,000) attack Middle Gate in waves; Persian archers barrage; Greek hoplites hold. Immortals and other Persian units wait. Greek casualties low; Persian casualties heavy (Herodotus 20,000 claim, modern ~1,000 per Cole & Livingston).
- **Day 2**: Immortals (10,000) attack the Middle Gate after the Medes fail; they also fail. Persians in the narrow gap killed; some fall into the sea and drown (Livius).
- **Night 2**: Ephialtes guides Hydarnes's detachment (~20,000 per Diodorus) along the Anopaea path.
- **Day 3, dawn**: Phocians guarding the path are bypassed; Greek position compromised. Leonidas dismisses most allies (Herodotus 7.220–222). About 2,000 remain (Spartans, Thespians, Thebans, helots).
- **Day 3, morning**: Thebans surrender (branded per Herodotus). Spartans and Thespians fight to the death on Kolonos hill against Persian arrows and spears; Leonidas killed (Herodotus 7.224–225).
- **End**: Persian victory; Greek casualties ~2,000 rearguard plus earlier losses. Herodotus claims 4,000 Greek dead (inflated by many moderns).

Duration: seven days total including three of direct combat (Wikipedia). Exact clock times are not given. For the sim, use day-windows and treat hours within a day as **not validated**.

### A5. Mechanics the sim must reproduce

1. **Frontage limitation**: The pass at the Middle Gate is ~100 m (wide end) and narrower at West and East Gates. Only a small frontage can engage at once. Persian numerical advantage has no effect on the main front; this is the central mechanic.
2. **Unit rotation / depth**: Spartans rotated in line (Herodotus 7.211, 7.224). The sim needs a rotation/fatigue model with depth ~8 at the front.
3. **Terrain-limited cavalry**: Persian cavalry cannot deploy effectively in the Pass; cavalry is excluded from the main front.
4. **Armour disparity**: Greek hoplites outclass Persian light infantry and archers in melee. Archers must be ineffective against shielded hoplites (archery barrage on day 1 fails).
5. **Flanking via Anopaea**: A small path opens a second front after day 2. The defenders (Phocians) must be overwhelmed on the path before the flanking column reaches the main line. Timing of flanking is the trigger.
6. **Morale / withdrawal**: Allied contingents may withdraw in the face of a flanking threat. Leonidas's dismissal of most allies on day 3 must be a decision variable.
7. **Surrender**: Thebans surrender; the sim should allow a surrender action for contingents.
8. **Final stand / attrition**: Once flanked, the rearguard fights on a hill with decreasing frontage; Persian arrows are the main killing mechanism on the final hill.

### A6. Casualties and plausible bands

- **Herodotus**: Persian ~20,000 dead on day 1–2; Greek 4,000 dead (Simonides and Herodotus).
- **Modern**: Persian ~1,000 (Cole & Livingston); Greek ~2,000 rearguard; Greek ~4,500 of ~7,000 including Phocians (Cole & Livingston).
- **Plausible ratio band**: Persian:Greek loss ratio 1:1 to 5:1 is consistent with the modern estimates. Herodotus's 5:1 is at the high end; the sim should not be validated against 20,000 Persian dead.

### A7. Validation checkpoints (Thermopylae)

1. **Day 1**: Greek line holds at Middle Gate through day 1. Persian losses / Greek losses > 3 (modern ~2:1 to 5:1 expected).
2. **Day 1**: Persian archers (initial barrage) cause < 10% Greek casualties on day 1.
3. **Day 2**: Immortals (10,000) attack the Middle Gate and fail. Greek line holds on day 2 with no break at the front.
4. **Day 2, night**: A flanking detachment of ~20,000 (Diodorus) reaches the Anopaea path; the Phocian guard is overwhelmed before dawn of day 3.
5. **Day 3, dawn**: Greek position at the Middle Gate is compromised within the first hours of day 3; allied dismissal occurs before the final stand.
6. On **day 3** the Thebans surrender and the Spartans and Thespians fight to the end. Leonidas dies. The claim that no one survived the final stand excludes the Theban prisoners and the contingents dismissed earlier.
7. **Overall**: Greek total losses between 4,000 and 7,000 (roughly 60–100% of starting force); Persian total losses between 1,000 and 20,000.
8. **Frontage**: At no time in days 1–2 are more than ~1 hoplite file engaged per 2 m of front width (approximating the Middle Gate constraint). **[UNVERIFIED]** frontage model constant.

---

## Part B: Battle of Gaugamela (331 BC)

### B1. Sources and reliability

| Source | Type | Notes |
|---|---|---|
| Arrian, *Anabasis* 3.8–15 | Primary-derived (2nd century AD), uses Ptolemy and Aristobulus | Most reliable narrative. Gives Persian 40,000 cavalry and 1,000,000 infantry; Macedonian 7,000 cavalry and 40,000 infantry. |
| Diodorus Siculus 17.53–61 | Later (1st century BC) | Persian 200,000 cavalry, 800,000 infantry. Casualties: Macedonian 500 infantry; Persian 90,000 killed. |
| Quintus Curtius Rufus, *Histories* 4.9–16 | Later (1st century AD), rhetorical | Persian 45,000 cavalry, 200,000 infantry. Persian dead 40,000; Macedonian 300 infantry. |
| Plutarch, *Life of Alexander* 31–33 | Later, moral framing | Persian 1,000,000 total. |
| Justin, *Epitome* 11.14 | Epitome | Brief. |
| Green, *Alexander of Macedon* (2013 ed.) | Scholarly biography | Cited in fetched material. |
| Engels (1980) | Scholarly | Persian army ≤100,000 argument. |
| Bosworth (*Conquest and Empire*, 1988) | Scholarly | **[UNVERIFIED]**: not retrieved in this session; cited here from prior knowledge. |
| Hammond (*Alexander the Great: King, Commander and Statesman*, 1980) | Scholarly | **[UNVERIFIED]**: not retrieved in this session. |
| Marciak et al., *Iraq* 83 (2021) | Scholarly | On visibility on the battlefield; fetched via Wikipedia bibliography. |

**Conflicts to flag:**
- Persian infantry: Arrian 1,000,000; Diodorus 800,000; Curtius 200,000; modern 40k–200k.
- Persian cavalry: Arrian 40,000; Diodorus 200,000; Curtius 45,000; modern 12k–45k.
- Macedonian: Arrian 40,000 infantry + 7,000 cavalry; modern ~31k heavy infantry, ~9k light infantry, ~7k cavalry (~47,000 total).
- Persian dead: Curtius 40,000; Diodorus 90,000; Wikipedia infobox 40,000–90,000. Captured: Arrian >300,000 (**[UNVERIFIED]**; captured figure likely inflated).
- River: sources call it the **Bumodus**, not Bumelus. Use Bumodus. **[UNVERIFIED]** whether Bumelus is a variant in any primary text.
- Macedonian casualties: infobox 1,100–1,500; Arrian ~100 infantry and ~1,000 cavalry (the cavalry figure is secondary-summary only); Curtius 300 infantry; Diodorus 500 infantry.

### B2. Order of battle

**Macedonian (Arrian 3.11–12):**
- Right wing: Alexander with Companion cavalry (~2,000), hypaspists, half the archers, Agrianian javelineers. Forward against scythed chariots with light infantry.
- Center: Phalanx (pezhetairoi), with Coenus and Simmias; battalions under Craterus and Simmias.
- Left wing: Parmenion with Thessalian and allied cavalry, under pressure from the Persian right (Mazaeus).
- Reserve: Rear phalanx battalions, which later dispersed the Persian/Indian cavalry that raided the camp.
- Oblique order: Alexander shifted the army rightward (the Macedonian line moved obliquely to the right, against the leveled ground).

**Persian (Arrian 3.8, 3.11; Curtius 4.12–13):**
- Left wing: Bessus commanded Bactrian cavalry with Dahae, Arachosian, Persian, Susian, Cadusian horse and Scythian cavalry (Wikipedia citing Arrian).
- Right wing: Mazaeus commanded Syrian, Median, Mesopotamian, Parthian units (Wikipedia citing Arrian).
- Center: Darius with the royal guard (Persian cavalry and Immortals, 10,000 per Wikipedia citing Arrian; modern 10,000), and Greek mercenaries (~2,000 hoplites; modern 8k–10k total Greek mercenaries).
- Scythed chariots: ~200 (modern and Wikipedia); Britannica: 50 center, 100 left (the split varies by source). Placed in front of the left wing (Bessus).
- Indian elephants: 15 (listed, not used in the fighting; captured in camp).
- Infantry, cavalry, archers: Archers ~1,500 (modern).

**Equipment and quality:**
- Macedonian phalanx: 5–6 m sarissa, pike formation; Companions heavily armoured heavy cavalry; hypaspists; Agrianians light javelin infantry.
- Persian: Bactrian and Scythian cavalry with bows/javelins; Persian/Median heavy cavalry (Immortals and royal guard); Greek hoplite mercenaries.

### B3. Terrain

- **Plain**: Leveled by Darius to improve the approach of chariots and cavalry (Wikipedia; Britannica). Vegetation cleared (Wikipedia).
- **Traps**: Sources say traps were laid and that Alexander knew of them; they were neutralized, unclear when. **Caltrops are not attested in the fetched sources** **[UNVERIFIED]**.
- **Front length**: Macedonian line "surpassed by over a mile" by the Persian front (Wikipedia/Arrian). Modern treatments estimate the Persian front at about 2 km with the Macedonian line about 1.5–1.6 km **[UNVERIFIED]**.
- **Bumodus river**: The river is named Bumodus in sources; site of the battle near Tel Gomel (Hebrew "Camel's Mount"), northern Iraq. Approx 36.4°N, 43.2°E **[UNVERIFIED]**.
- **Gaugamela village**: Means "Camel's House" in Aramaic-style etymology.

### B4. Timeline (phase-based)

Ancient sources do not give clock times. The following phases are ordered; durations are sim assumptions.

- **Pre-battle**: Alexander crossed the Tigris in late September 331 BC; lunar eclipse 20–21 September. Alexander rested troops four days before the battle (Wikipedia). Battle on 1 October 331 BC.
- **Phase 1, initial approach**: Macedonian army moves obliquely to the right, forcing the Persian line to shift; Darius responds by shifting his own line to match.
- **Phase 2, chariot attack**: Scythed chariots (~200) launched against Alexander's right wing / left of Macedonian line. Light infantry (Agrianians, archers) and hypaspists stop most with javelins; survivors dealt with by infantry and armed grooms (Wikipedia citing Arrian). Chariots killed or disabled many; exact count not in sources.
- **Phase 3, Persian flanking attacks**: Persian right (Mazaeus) attacks Parmenion's left wing; Parmenion's wing surrounded and in disorder; sends messages for help (Wikipedia). Persian left (Bessus) also presses.
- **Phase 4, Alexander's decision**: Alexander chooses to help Parmenion rather than pursue. Turns back with Companion cavalry.
- **Phase 5, gap**: Simmias's pezhetairoi cannot follow Alexander's attack, opening a gap in the Macedonian line (Wikipedia).
- **Phase 6, Companion wedge charge**: Alexander's wedge (Companions, hypaspists, four phalanx battalions per Britannica) strikes the weakened Persian centre, targeting Darius's royal guard and the Greek mercenaries. Arrian: charge directed against Darius's position.
- **Phase 7, Persian camp raid**: Persian and Indian cavalry that broke through the gap went to loot the camp rather than attack the phalanx or Parmenion's rear. They attempted to rescue Sisygambis (who refused to leave). Rear reserve phalanx dispersed them (Wikipedia).
- **Phase 8, Darius flees**: Arrian: Darius was the first to turn and flee when Macedonian cavalry and phalanx attacked. No clock time.
- **Phase 9, Parmenion's wing relieved**: Remaining Persian cavalry on the left (Bessus) and right (Mazaeus) disintegrate.
- **Outcome**: Decisive Macedonian victory; Persian army collapse. Persian camp captured with 4,000 talents (Wikipedia). Arrian: over 300,000 captured **[UNVERIFIED]**.

### B5. Mechanics the sim must reproduce

1. **Oblique order**: The Macedonian line must be built as a rotation, with the right wing advanced/retracted relative to the center; the Persian line shifts to counter. The sim needs an oblique-approach geometry, not a parallel line.
2. **Frontage disparity**: Persian front over a mile longer; modelling overlap is essential. Persian units beyond the Macedonian right overlap and can flank.
3. **Chariot mechanics**: Chariots work only on cleared ground. Javelin and light infantry must neutralize most before contact. Survivors are cleaned up by infantry and grooms. Chariots are a short-duration threat; a sim should model neutralization by missile/light-infantry and survivors removed quickly.
4. **Gap creation**: The sim must model a failure of coordination (Simmias's battalions cannot follow), opening a gap. Gap creation must be an emergent event from a commander's decision, not a scripted one.
5. **Command decapitation / collapse**: Darius's flight triggers collapse of the Persian center. Model: commander loss or flight → morale break → rapid unit dissolution.
6. **Parmenion's threatened flank**: The left must be able to request reinforcement; the sim needs a player-or-AI decision to divert the Companions from pursuit to rescue.
7. **Camp raid**: Units that break through can divert to loot (raid) instead of pressing the attack, which allows the Macedonian rear to hold.
8. **Armour disparity**: Companion heavy cavalry and sarissa phalanx outclass Persian light cavalry and chariots in melee.

### B6. Casualties and plausible bands

- **Ancient claims**: Persian 40,000 (Curtius) to 90,000 (Diodorus) killed; Macedonian 300–1,500.
- **Modern**: Persian 40,000–90,000 per infobox; Macedonian 1,100–1,500 (infobox).
- **Plausible ratio band**: Persian:Macedonian loss ratio of roughly 25:1 to 80:1 is consistent with ancient claims. The sim should aim for Persian losses in the tens of thousands with Macedonian losses under ~2,000 (roughly 2–4% of ~47,000).

### B7. Validation checkpoints (Gaugamela)

Ancient sources do not give clock times; **the sim should use phase-ordering checkpoints rather than hard clock times** unless the team decides a duration. Suggested durations (sim assumption, **[UNVERIFIED]**): battle proper ~2–4 hours.

1. **Approach**: Macedonian line achieves oblique rightward shift before first contact.
2. **Chariots**: Persian scythed chariots (~200) are neutralized (killed, disabled, or dispersed) within the first ~10–15% of the battle's duration; Macedonian losses from chariots are light (< 5% of the right wing).
3. **Persian flanking**: Persian right (Mazaeus) overlaps and attacks Parmenion's left; Parmenion's left is in disorder and sends for help before Alexander's charge.
4. **Gap**: A gap opens in the Macedonian center (Simmias's battalions) before the Companion charge.
5. **Companion charge**: The Companion wedge strikes the Persian center in the window after the gap opens; the royal guard and Greek mercenaries are the first casualties.
6. **Darius flight**: Darius flees after the Companion charge, before the Persian left/right fully collapse. Persian center breaks after Darius flees.
7. **Camp raid**: Persian/Indian cavalry raid the camp; the rear phalanx disperses them (Macedonian rear reserves active).
8. **Outcome**: Persian losses ≥ 40,000 and Macedonian losses ≤ 2,000. Persian:Macedonian ratio ≥ 20:1.
9. **Front length**: Persian front ~1 mile (1.6 km) longer than Macedonian; sim must allow overlap.

---

## Part C: Cross-cutting notes for the simulator

- **Frontage and overlap** are the two most important constraints for both battles. Thermopylae frontage is capped by the Pass (~100 m at the Middle Gate); Gaugamela frontage is open but the Persian front overlaps the Macedonian by ~1+ mile.
- **Terrain modifications**: Darius's leveling and traps (Gaugamela) and the Pass's geometry (Thermopylae) must be inputs, not outputs.
- **Commander status**: Leonidas's death ends the Greek main line; Darius's flight ends the Persian center. Both are decision events, not kinetic ones.
- **Validation tolerance**: Ancient numbers are unreliable by 1–2 orders of magnitude. Validate against modern estimates (Thermopylae Persian 40k–300k, Greek ~7,000; Gaugamela Persian 52k–270k, Macedonian ~47,000) and against ratio bands rather than absolute casualties.

## Open items (not resolved in this session)

- Middle Gate and West/East Gate exact widths.
- Anopaea path length.
- Bosworth and Hammond specific claims on Gaugamela (oblique order, chariot count, Persian numbers): **not retrieved**.
- Cartledge and Lazenby specific page references for Thermopylae: partially retrieved.
- Caltrops (Gaugamela): not attested in fetched sources.
- Bumelus vs Bumodus: sources use Bumodus.
- Gaugamela battle duration: no ancient source gives clock times.
