# Tactical Formations Catalog for the Battle Simulation Engine

Scope: Marathon, Thermopylae, Gaugamela, Hydaspes, Cannae, Zama, Hastings, Agincourt, Cowpens/Bunker Hill (AWI), Austerlitz, Waterloo.

## Status and how to read the numbers

- **Historical evidence is thin for most numbers.** Frontage, depth and rank counts are the only figures with partial documentary support. Every multiplier, change time, fatigue, recovery and terrain value is a **design estimate (E)** for the engine. Treat them as tuning starting points, not measurements.
- **Sourced (S)** values below come from the search results cited in the notes. **Unverified (U)** marks claims I could not confirm from a primary text in this pass.
- Thermopylae is not covered by a dedicated formation entry. Its phalanx and Spartan rotation entries are the relevant ones; a dedicated narrow-front model is recommended.

## Column legend

- **F**: frontage per man (m). **D**: front-to-back spacing per rank (m).
- **Ranks**: typical / fighting / firing ranks.
- **Atk / Def (melee)** and **Mis**: multipliers vs. the baseline line (1.0). Mis = missile defence (shields, overhead cover).
- **Shield**: L = left arm (protects left side, drives rightward drift), F = frontal, - = none.
- **Spd / Whl**: speed and turn-rate multipliers. **Chg**: time to change formation (s).
- **Fat**: fatigue multiplier (>1 tires faster). **Terr**: cohesion sensitivity to rough ground (0 to 1). **Rec**: cohesion recovery (relative). **Dens**: morale bonus from density. **Cav**: cavalry resistance. **Art**: artillery vulnerability (density). **Fl/Re**: flank/rear exposure (H/M/L).

## Master table

| Formation | F | D | Ranks | Atk/Def | Mis | Shield | Spd | Whl | Chg | Fat | Terr | Rec | Dens | Cav | Art | Fl/Re |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Hoplite phalanx (Marathon, Thermopylae) | 1.0 S | 1.2 E | 8 / 4 / 0 | 1.0 / 1.0 | 0.7 | L | 1.0 | 0.4 | 30 | 1.3 | 0.7 | 0.5 | +0.2 | 0.8 | 0.8 | H/H |
| Thinned-centre phalanx (Marathon) | 1.0 | 1.2 | 4 centre, 8 wings / 4 / 0 | 0.9 centre, 1.0 wings | 0.7 | L | 1.0 | 0.4 | 35 | 1.3 | 0.7 | 0.5 | +0.2 | 0.8 | 0.8 | H/H |
| Spartan rotation (Thermopylae) | 1.0 | 1.2 | 8 / 4 / 0 | 1.0 / 1.1 | 0.7 | L | 1.0 | 0.4 | 40 | 1.1 | 0.7 | 0.8 | +0.3 | 0.8 | 0.8 | H/H |
| Macedonian syntagma (sarissa) | 0.9 | 1.0 | 16 / 5 / 0 | 1.4 / 1.3 | 0.9 | L | 0.9 | 0.3 | 60 | 1.5 | 0.8 | 0.4 | +0.2 | 1.2 | 1.0 | H/H |
| Hypaspist | 1.0 | 1.2 | 8 / 4 / 0 | 1.1 / 1.1 | 0.9 | L | 1.1 | 0.5 | 25 | 1.1 | 0.5 | 0.7 | +0.2 | 0.9 | 0.8 | M/M |
| Companion wedge (embolon) | 1.5 | 2.0 | 8-12 / 1 / 0 | 1.8 / 0.9 | 0.6 | - | 1.2 | 0.3 | 20 | 1.4 | 0.9 | 0.3 | +0.4 | 0.6 | 0.6 | H/H |
| Thessalian rhombus | 1.2 | 1.8 | 5 / 1 / 0 | 1.5 / 0.8 | 0.6 | - | 1.2 | 0.4 | 30 | 1.3 | 0.8 | 0.3 | +0.2 | 0.7 | 0.6 | H/H |
| Persian sparabara shield wall + archers | 1.0 | 1.0 | 2 shield + archers / 1 / 1 | 0.7 / 0.9 | 1.4 | F | 0.8 | 0.5 | 45 | 1.0 | 0.5 | 0.6 | +0.1 | 0.5 | 1.0 | H/H |
| Scythed-chariot line (Gaugamela) | 2.0 | 1.0 | 1 / 1 / 0 | 1.2 vs inf, 0.4 vs pike | 0.5 | - | 1.6 | 0.2 | 60 | 1.0 | 0.9 | 0.1 | 0 | 0.2 | 0.5 | H/H |
| Elephant screen (Hydaspes, Zama) | 3.0 | 4.0 | 1 / 1 / 0 | 1.1 | 0.5 | - | 0.6 | 0.3 | 60 | 2.0 | 0.7 | 0.2 | 0 | 0.4 | 0.8 | H/H |
| Roman triplex acies (manipular) | 0.9 | 1.5 | 10 per line / 2-3 / 0 | 1.0 / 1.0 | 1.0 | F (scutum) | 1.0 | 0.6 | 20 | 1.0 | 0.3 | 0.9 | +0.3 | 0.8 | 0.8 | M/M |
| Quincunx / checkerboard (Roman) | 1.0 | 1.5 | as above | 1.0 / 1.0 | 1.0 | F | 1.0 | 0.6 | 40 | 1.0 | 0.3 | 0.9 | +0.3 | 0.8 | 0.8 | M/M |
| Deepened maniples (Cannae, Roman) | 0.8 | 0.8 | 12-16 / 3 / 0 | 1.1 / 1.1 | 1.0 | F | 0.8 | 0.4 | 40 | 1.3 | 0.5 | 0.5 | +0.2 | 0.7 | 0.9 | H/H |
| Hannibal's crescent (lunate) | 1.0 | 1.2 | 6-8 / 3 / 0 | 0.8 centre, 1.2 Libyan wings | 0.9 | F | 1.0 | 0.5 | 45 | 1.1 | 0.4 | 0.6 | +0.1 | 0.7 | 0.8 | H/H |
| Scipio's maniple lanes (Zama) | 1.0 | 1.5 | 10 / 3 / 0 | 1.0 | 1.0 | F | 1.0 | 0.6 | 15 | 1.0 | 0.3 | 0.9 | +0.2 | 0.8 | 0.8 | M/M |
| Saxon shield wall (Hastings) | 0.5 | 0.6 | 3-4 / 1-2 / 0 | 0.9 / 1.4 | 1.2 | F/L (overlap) | 0.9 | 0.2 | 20 | 0.9 | 0.4 | 0.5 | +0.3 | 1.3 | 1.0 | M/H |
| Norman conroi (Hastings) | 1.2 | 1.5 | 4-6 / 1-2 / 0 | 1.4 / 1.0 | 0.6 | F | 1.2 | 0.5 | 30 | 1.2 | 0.6 | 0.5 | +0.2 | 0.8 | 0.8 | H/H |
| Longbow herce/wedge with stakes (Agincourt) | 1.5 | 2.5 | 6 / 1 / 6 | 0.5 / 0.6 | 1.0 | - | 0.9 | 0.5 | 40 | 1.1 | 0.7 | 0.4 | +0.2 | 2.5 (stakes) | 1.0 | H/H |
| Dismounted men-at-arms, deep column (Agincourt) | 1.0 | 1.0 | 12 / 6 / 0 | 1.0 / 1.1 | 0.8 | F | 0.6 | 0.2 | 60 | 1.8 | 0.9 | 0.2 | +0.4 | 0.9 | 1.4 | H/H |
| Napoleonic line, 2 rank | 0.56 S (22 in) | 0.8 E | 2 / 2 / 2 | 0.7 / 0.8 | 1.2 | - | 1.0 | 1.0 | 15 | 0.9 | 0.4 | 0.8 | +0.4 | 0.4 | 0.9 | H/H |
| Napoleonic line, 3 rank | 0.66 S (26 in) | 0.8 E | 3 / 2 / 2-3 | 0.8 / 0.9 | 1.1 | - | 1.0 | 1.0 | 15 | 0.9 | 0.4 | 0.7 | +0.3 | 0.5 | 0.9 | H/H |
| Napoleonic column of battalions/divisions | 0.5 E | 0.6 E | 16 / 3 / 2 | 1.1 / 0.5 | 0.5 | - | 1.2 | 0.4 | 60 | 1.2 | 0.7 | 0.6 | +0.1 | 0.3 | 2.0 | H/H |
| Ordre mixte | 0.8 | 0.8 | 6 / 2 / 2 | 1.0 / 1.0 | 0.9 | - | 1.0 | 0.6 | 25 | 1.0 | 0.5 | 0.6 | +0.2 | 0.6 | 1.2 | M/M |
| Attack column (d'Erlon, Waterloo) | 0.6 E | 0.8 E | 16 / 3 / 0 | 1.3 / 0.4 | 0.5 | - | 1.1 | 0.3 | 60 | 1.5 | 0.8 | 0.3 | +0.2 | 0.2 | 2.2 | H/H |
| Square / oblong | 0.6 E | 0.8 E | 4-8 / all / 0 | 0.6 / 1.5 (vs cav) | 1.0 | - | 0.3 | 0.0 | 40 | 1.4 | 0.6 | 0.3 | +0.3 | 2.0 | 1.6 | none |
| Échelon | 1.0 | 1.0 | 2-3 / 2 / 2 | 1.0 | 1.0 | - | 1.0 | 0.6 | 30 | 1.0 | 0.6 | 0.6 | +0.2 | 0.7 | 1.0 | M/L |
| Skirmish chain (light infantry) | 3-6 E | 1.0 | 1 / 1 / 1 | 0.4 / 0.4 | 0.8 | - | 1.4 | 1.0 | 5 | 0.8 | 0.3 | 1.0 | 0 | 0.2 | 0.3 | H/H |
| Cavalry line | 2.0 E | 1.0 | 2 / 2 / 0 | 1.0 / 0.8 | 0.6 | - | 1.0 | 0.6 | 20 | 1.0 | 0.6 | 0.5 | +0.1 | 1.0 | 0.9 | H/H |
| Cavalry column | 1.6 E | 1.0 | 6 / 3 / 0 | 1.4 / 0.7 | 0.5 | - | 1.2 | 0.4 | 20 | 1.1 | 0.7 | 0.5 | +0.1 | 0.9 | 1.0 | H/H |
| Cavalry échelon | 1.8 E | 1.0 | 2-3 / 2 / 0 | 1.1 / 0.8 | 0.6 | - | 1.1 | 0.5 | 25 | 1.0 | 0.6 | 0.5 | +0.1 | 0.9 | 0.9 | M/M |
| Continental line (AWI open order) | 0.7 E | 0.8 E | 2-3 / 2 / 2 | 1.0 / 1.0 | 1.1 | - | 1.0 | 0.9 | 20 | 1.0 | 0.4 | 0.6 | +0.2 | 0.4 | 0.9 | H/H |
| Militia line (AWI, Cowpens) | 0.9 E | 0.9 E | 1-2 / 1 / 1 | 0.7 / 0.6 | 1.0 | - | 1.0 | 0.8 | 15 | 0.8 | 0.3 | 0.3 | 0 | 0.4 | 0.8 | H/H |
| Rifle skirmish line | 4.0 E | 1.0 | 1 / 1 / 1 | 0.5 / 0.5 | 1.0 | - | 1.3 | 1.0 | 5 | 0.8 | 0.3 | 1.0 | 0 | 0.2 | 0.3 | H/H |

## Notes by battle

### Marathon (490 BCE)
Herodotus 6.111-112 (not fetched in this pass; cited via the secondary sources below) describes a Greek line extended to the Persian front. The thinned-centre reading (centre four deep, wings eight) is a modern interpretation, not explicit in the text I could check. Sources: [National Geographic, Marathon](https://www.nationalgeographic.com/history/magazine/2020/01-02/battle-marathon-persia/) and [warhistory.org, Marathon II](https://warhistory.org/2018/09/02/the-battle-of-marathon-490-bc-ii/). The Persian sparabara shield wall with archers behind is attested in the same secondary material. Flag: the claim that the thinned centre was deliberate is **U**.

### Thermopylae (480 BCE)
No separate entry. The phalanx rows apply, but the defile limits frontage. Recommend a narrow-front override (F and wings collapsed). Spartan rotation is a Herodotus/Xenophon-era tradition and its mechanics are **U** in this pass.

### Gaugamela (331 BCE)
Scythed chariots were placed forward; Macedonian phalanx gaps let them through to pikes behind, and light troops fired on the teams. Source: [HistoryRise, Gaugamela](https://historyrise.com/article/gaugamela-and-the-lessons-for-modern-military-strategy-and-tactics/). The chariot row reflects that the chariots largely failed. Scythed chariot values are **E**.

### Hydaspes (326 BCE)
Elephants fronting Porus's line; the phalanx and Companion wedge rows apply to Alexander. Elephant screen values are **E**. Consider the panic effect on adjacent units from the elephant entry, which is a special rule to add.

### Cannae (216 BCE)
Hannibal's crescent (weak Gauls/Iberians centre, Libyan wings) with the centre giving way into a concave pocket. Source: [Britannica, Cannae](https://www.britannica.com/print/article/92664) and [World History Encyclopedia, Cannae](https://www.worldhistory.org/Battle_of_Cannae/). Sources disagree on the Roman depth: some say the legions were deeper than wide, others a massed block with no gaps. The deepened-maniple row is therefore **U**; Polybius Book 3 should be checked directly.

### Zama (202 BCE)
Hannibal's elephants charged first, mauling the velites but making little impression on the legionaries. Source: [AcoUP, War Elephants](https://acoup.blog/2019/07/26/collections-war-elephants-part-i-battle-pachyderms/). The maniple-lane mechanic (Scipio opening lanes for elephants) is widely reported but was not confirmed in this pass (**U**). Lane timing (Chg 15) is **E**.

### Hastings (1066)
Saxon shield wall: shields overlapping, weak on the left flank. Norman conroi: cavalry and infantry units with a feigned-retreat mechanic. Shield-wall values are **E** informed by the shield-side reasoning in Thucydides 5.71, which explains the rightward drift from left-arm shields. Source: [Perseus, Thucydides 5.71](https://cts.perseids.org/read/greekLit/tlg0003/tlg001/1st1K-eng1/5.71.1-5.71.3).

### Agincourt (1415)
Longbowmen in wedges behind stakes, with English men-at-arms dismounted in depth. Source: [Marines, Lessons of Agincourt (PDF)](https://www.mca-marines.org/wp-content/uploads/The-Lessons-of-Agincourt.pdf). The stake value (Cav 2.5) and French deep-column depth (12 ranks) are **E**/**U**; the depth should be confirmed against a chronicle.

### Cowpens and Bunker Hill (AWI)
Bunker Hill: line-versus-column and open-order line values with rank counts E. Cowpens: militia line, then Continental line, with the rifle skirmish line in front. Rows are **E**. Sources for specific ranks were not located in this pass.

### Austerlitz (1805) and Waterloo (1815)
Napoleonic line/column rows use: French ~26 in (0.66 m) and British ~22 in (0.56 m) frontage, with the 2 vs. 3 rank distinction. Sources: [Balagan, Napoleonic line/column/square](https://balagan.info/battalion-line-column-and-square-tactical-formations-during-the-napoleonic-wars) and [Napoleon Guide, Infantry formations](https://napoleonguide.com/infantry_formations.htm). Square and column depth varies by source (4-6 ranks; hollow four-line squares), so the square row is **U** on depth. Column rows and the d'Erlon attack column are **E**. General overview: [Wikipedia, Napoleonic tactics](https://en.wikipedia.org/wiki/Napoleonic_tactics) and [Wikipedia, Column (formation)](https://en.wikipedia.org/wiki/Column_(formation)).

## Key uncertainties and next steps

1. Polybius Book 3 (Cannae) and Book 6 (Roman triplex acies) are the primary sources to verify maniple depth and rank counts. Not yet fetched.
2. Herodotus Book 6 (Marathon) and Book 7 (Thermopylae) need direct reading for the thinned-centre and rotation claims.
3. Arrian 3.13-15 (Gaugamela) and Polybius 15 (Zama) to confirm lanes and chariot handling.
4. The Napoleonic values should be checked against a battalion-tactics primary text, not only the secondary sites.
5. All multipliers, change times, fatigue and recovery figures are design estimates and should be calibrated against the engine's outcomes, not the historical record.
