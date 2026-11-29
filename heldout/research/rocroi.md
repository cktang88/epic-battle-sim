# Rocroi, 19 May 1643 — research notes (held-out)

## Sources
- Wikipedia, "Battle of Rocroi" (fetched 2026-11-29): French 23,000 (16,000 inf, 7,000 cav, 12 guns); Spanish 23-26,000 (15-19,000 inf, 8,000 cav per infobox, 18 guns); French losses ~4,000; Spanish: Melo reported 6,000 casualties and 4,000 captured; modern estimates of Spanish dead 4,000-8,000; total 7,300-15,000 K/W/C; of ~7,000 Spanish infantry only 390 officers and 1,386 men escaped; Fontaine killed; all guns lost.
- Search 2026-11-29 (Britannica, warhistory.org, Wikipedia-derived OOB): Britannica Spanish 26,000 vs French 22,000; another source Spanish ~15,000 inf (Spanish tercios ~4,500) and ~5,000 cav; French ~16,000 inf, ~6,000 cav. Germans and Walloons broke, Spanish tercios held; a disputed surrender episode (terms vs. shots at Enghien).
- Modern: Wilson, *Europe's Tragedy*; González de León, *The Road to Rocroi*; the revisionist view (Spanish army not "destroyed": tercios capitulated with honours) is noted; I keep the conventional sequence but wide loss bands.

## Numbers used
Spanish: 5 Spanish tercios (600 pike + 800 shot), 2 Italian (650 + 850), 5 Walloon/German regiments (500 + 900), 1,000 musketeers in the wood, 2 × 2,500 horse, 18 guns → 23,234.
French: 15 front/second-line battalions (300 pike + 500 shot), 3 reserve battalions, 500 commanded musketeers, 3,000 + 2,500 + 1,000 horse, 12 guns → 21,496.
Bands: Spanish losses 0.28-0.65; captured 0.12-0.35; French 0.08-0.20. No clock times: dawn start (~04:30) to late morning.

## Components (this is the era the libraries cover worst)
- **Gap:** no pike-and-shot unit or formation. Each tercio/battalion is two elements: a `phalangite` pike block and a musket element (`austrian_line` / `fr_line` in `line3`, 6 ranks) 35 m in front.
- **Gap:** no matchlock musket (Napoleonic flintlock `musket`, rof 2/min, used).
- **Gap:** no 17th-century artillery: `foot_art_12` / `foot_art_6` (Napoleonic rates, 100-140 rounds) used for Spanish/French guns.
- **Gap:** no wheel-lock pistol cavalry: `cuirassier` (sword, no firearm) used for both sides' horse.
- Era `early_modern`.

## Scripted orders
Enghien's musketeers against the wood; Gassion/Enghien on Alburquerque; La Ferté's unauthorised advance; Isembourg's counter-charge and pursuit; the French first line advancing; Sirot's reserve against Isembourg; Enghien's ride behind the Spanish army (first the second line, then Isembourg's rear), then the general assault on the tercios with guns. Conditions trigger each phase on the previous one, not on clock times.
