# Armour and kit masses, and how load splits between limbs and torso

Research note for the battle simulator. Scope: mass of each armour and equipment component by period, total carried load, and how much of it is borne by the limbs (arms, legs, feet) versus the torso and head.

Status legend: **V** = verified against a fetched text in this session; **S** = secondary or summary only (cited by a fetched page, or a fetched page's uncited statement); **D** = derived by arithmetic from V/S inputs; **U** = unverified assumption, flagged for the simulator to treat as a parameter; **G** = gap, not found.

Conversion: 1 lb = 0.4536 kg.

**Access limits in this session.** The web-search budget for this turn was exhausted after three queries, so the remaining work used direct fetches of Wikipedia pages and one PLOS ONE article. Fetches of Wikipedia were run through a summarising reader, so quoted figures are as the reader reported them; where a figure is marked uncited, the fetched page gave no source. The Met collection page returned HTTP 429. Roth (2009), Askew (2011), Williams (2010) and the Royal Armouries catalogues were not accessed. The limb-borne splits below are therefore mostly **U** and need the sources named in section 8.

---

## 1. Greek hoplite

### 1a. Aspis (shield)

- Mass 6.5 to 8 kg (14 to 18 lb). **S** (English Wikipedia "Hoplite", fetched; cites Zimmel/Todd, "Hoplites Arms and Armor", and Fink 2014, *The Battle of Marathon in Scholarship*, p. 32; the figure itself is not separately verified against those works).
- The aspis is carried on the left arm, with a grip and a shoulder strap, so its mass is upper-limb load. **U** (standard hoplology; not checked against a primary source here).

### 1b. Full bronze panoply (total)

- "Nearly 32 kilograms (70 lb)" for full bronze armour. **S** (English Wikipedia "Hoplite", fetched). No citation is attached to this figure. It is higher than the Dendra replica total (section 1c), so treat it as an upper bound for a full bronze panoply, not a central value. **U**.

### 1c. Dendra panoply (Flouris et al. 2024)

- Source: Flouris et al., *PLOS ONE* 2024, doi 10.1371/journal.pone.0301494 (fetched, Materials and methods, Study 3). **V**.
- Replica armour plus helmet: **23.32 kg**, measured on a precision scale. **V**. This is the user's 23.3 kg figure.
- Original Dendra armour, as estimated in the same passage: about **18 kg**, with one handguard and part of the greaves missing. **V**.
- Replica sword (Mycenaean cruciform): **1.2 kg**, 0.85 m long. **V**.
- Replica spear (2.2 m ashwood with copper head): **0.46 kg**. **V**.
- Per-component masses (cuirass, shoulder guards, neck guard, waist plates, arm guards, greaves, helmet): not in the article text. The article says they are in S9 Fig in the supplementary S1 File. **G**. Not fetched.
- The shield is not described in the methods, and the 23.32 kg figure appears to exclude it. **U**.
- Derived hoplite kit (D): replica armour plus helmet 23.32 + sword 1.2 + spear 0.46 + aspis 6.5 to 8 = **31.5 to 33.0 kg**. Using the original-armour estimate of 18 kg instead gives **26.2 to 27.7 kg**. The simulator's central value should be the original-armour version, since it is an estimate of a real panoply, not a replica. **D**.

### 1d. Linothorax

- No mass figure. The article gives thickness only (about 0.5 cm). **V** (fetched, English Wikipedia "Linothorax"; "lesser weight" is given only as one qualitative reason for adoption). **G** for mass.

### 1e. Bronze cuirass alone, helmet, greaves (pair), spear, sword

- Bronze cuirass alone: **G** (no figure in the fetched "Hoplite" or "Linothorax" pages).
- Helmet alone: **G**.
- Greaves (pair): **G** (fetched "Greave" article gives none; its eight citations contain none).
- Spear and sword: the fetched "Hoplite" page gives length and diameter only. Use the Dendra replica masses above (0.46 kg spear, 1.2 kg sword). **S**, plus a single replica each.

---

## 2. Macedonian phalangite

### 2a. Sarissa

- Infantry sarissa approximately **5.5 to 6.5 kg (12 to 14 lb)**, described as the scholarly view based on the Vergina finds. **S** (English Wikipedia "Sarissa", fetched; no footnote for this figure).
- Connolly's reconstruction: **4.05 kg (9 lb)**, for a 5.8 m cherry-wood infantry spear. Source Connolly 2000, pp. 109 to 112. **S** (cited by the fetched page; not checked against Connolly).
- The Vergina iron leaf-shaped piece, **1.235 kg**, may be a spear butt or a ceremonial head, not a sarissa mass. **S**.

### 2b. Phalangite shield

- Size only: about 60 cm (Alexander), about 45 cm (Hellenistic), 65 to 75 cm (other scholars). **S**.
- Mass: **G**. The fetched page gives none.

### 2c. Body armour and total kit

- Hellenistic phalangite armour and total kit mass: **G**. The fetched page compares it to a Roman kit "not less than 20 kg (44 lb)" (Bar-Kochva 1976, pp. 54, 65, 161 to 162; cited secondhand, **S**), and says the Hellenistic kit may have been lighter, without a number.

---

## 3. Roman legionary

### 3a. Scutum

- **10 kg (22 lb)**. **S** (English Wikipedia "Scutum", fetched; cites Sabin, van Wees and Whitby 2007, *Cambridge History of Greek and Roman Warfare*, vol. 1, p. 196).
- Carried on the left arm and held by a grip and a boss, so it is upper-limb load. **U**.

### 3b. Lorica hamata (mail)

- "A standard lorica hamata weighed around **11 kg (24 lb)**." **S** (English Wikipedia "Lorica hamata", fetched; sentence has no inline citation).
- Ring count 35,000 to 40,000 (DeVries and Smith 2007); ring size about 5 mm inside and 7 mm outside (Goldsworthy 2011). **S**. These are not mass figures.
- The article says the weight "placed a concentrated strain on the wearer's shoulders" (DeVries and Smith 2007). No figure given. **S**.

### 3c. Lorica segmentata

- Mass: **G**. The fetched page gives no weight. The Bishop 2002 monograph is in its bibliography and may contain one; not accessed.

### 3d. Pilum

- "A pilum had a total weight between **1 and 2.5 kg (2 and 5 lb)**." **S** (English Wikipedia "Pilum", fetched; tagged [citation needed]; no source).

### 3e. Galea, gladius, single greave (ocrea)

- Galea, gladius and ocrea masses: **G**. The fetched Scutum and Lorica pages give no figures.

### 3f. Total kit

- "Not less than 20 kg (44 lb)" for a Roman soldier's kit. **S** (Bar-Kochva 1976 via the Wikipedia "Sarissa" page; not checked against Bar-Kochva).
- Derived from the verified and secondary parts (D): scutum 10 + lorica hamata 11 + pilum 1 to 2.5 = **22 to 23.5 kg** for shield, mail and pilum alone. This is consistent with the 20 kg total, and suggests the 20 kg figure may apply to a kit without the full daily load. **D**.
- Roth, *The Logistics of the Roman Army* (2009), the source the brief names for the marching load: **G**. Not accessed.

---

## 4. Celtic and Gallic warrior

- Shield, mail, helmet, weapon masses: **G**. The fetched "Scutum" page gives no figure for the Gallic or Celtic shield. The fetched "Mail (armour)" page gives no warrior-kit figure.
- Simulator note: no sourced Celtic mass is available in this session. Use the Roman scutum and mail figures as an upper-bound proxy only, and mark it **U**.

---

## 5. Medieval

### 5a. Mail hauberk, sleeves and chausses

- Full hauberk mass: **G**. Not found in the fetched "Mail (armour)" page.
- Sleeve share and chausses mass: **G**.
- The fetched "Mail (armour)" page gives "up to 4 kg (8.8 lb)" of mail worn under butchers' white coats (Schlosser 1998). This is not armour and should not be used for hauberk mass. **S**, discarded.
- The article says mail weight falls mainly on the shoulders and can be shifted with a belt. No proportion given. **S**.
- Lorica hamata figure (11 kg, section 3b) is the nearest verified-in-scope mail mass. **S**.

### 5b. Padded gambeson or jack

- Mass: **G**.
- Layer count: about 18 (Embleton 2001, p. 67) or about 30 (Embleton and Howe 1994, p. 47) layers of cotton, linen or wool. **S**. Layer count is not mass.

### 5c. 15th-century plate harness by part

- Full suit of well-tempered plate: **15 to 25 kg (33 to 55 lb)**. **S** (English Wikipedia "Plate armour", fetched; cites Lawrence James 2003, *Warrior Race*, p. 119).
- Specialised jousting armour: "as much as 50 kg (110 lb)". **S** (uncited on the fetched page).
- Breastplate, backplate, arm harness, leg harness, sabatons, helm: **G**. Not found in the fetched pages. Askew 2011 and Williams 2010 are the intended sources and were not accessed. Royal Armouries and Met catalogues were not reached (Met returned 429).
- Derived full harness, limb-borne share: **G**.

### 5d. Agincourt-era men-at-arms and English archer kit

- **G** for both. Not searched in this session.

---

## 6. Napoleonic infantry and cavalry

### 6a. Musket

- Brown Bess, infobox mass: **3.95 to 4.59 kg (8.7 to 10.12 lb)**. **S** (English Wikipedia "Brown Bess", fetched; cites Blackmore 1994, p. 277).
- India Pattern: "around 9.11 pounds (4.13 kg)". **S** (cites Reid 2016, p. 28).

### 6b. Bayonet, cartridge box, pack, greatcoat, water bottle

- Bayonet: **G** (Brown Bess page gives none).
- Cartridge box with 60 rounds: **G** for the box. The Brown Bess page gives a cartridge weight of 45 g (1.6 oz; Rodgers 1960, pp. 93 to 94). **S**. Sixty such rounds would be about 2.7 kg before the box. **D**.
- Pack, greatcoat, water bottle: **G**.

### 6c. Shako

- Dimensions only (for example, 19 cm height and 24.4 cm top diameter for the 1810 French line shako). **S** (English Wikipedia "Shako", fetched). Described qualitatively as "heavy". Mass: **G**.

### 6d. Cuirassier cuirass, helmet and boots

- Mass of cuirass, helmet or boots: **G**. The fetched "Cuirassier" page gives none. It says the Napoleonic cuirass was "quite cumbersome and hot". **S**.

---

## 7. Summary table

Totals are for armour and the kit named. "Limb-borne" is the part carried on arms, legs and feet, for example a shield on the arm, a sword in the hand, greaves on the legs. The torso and head column is the remainder. Limb-borne splits are **U** (assumption) unless marked otherwise. No source in this session gives a measured limb or torso split.

| Unit / type | Total carried kg (range) | Limb-borne kg (range) | Typical body clothing | Confidence |
|---|---|---|---|---|
| Greek hoplite, Dendra-type panoply (armour + helmet + aspis + spear + sword) | 26 to 33 (D, from 23.32 replica and 18 original estimate, plus S/V items) | G (aspis 6.5 to 8 kg is upper-limb; greaves and arm guards unknown) | Linen or padded undergarment, not specified (G) | Total: medium. Split: low |
| Hoplite, full bronze panoply upper bound | up to about 32 (S, uncited) | G | as above | Low |
| Linothorax hoplite | G | G | Linen layers, thickness about 0.5 cm (V) | Low (mass not found) |
| Macedonian phalangite (sarissa + small shield + kit) | sarissa 4 to 6.5 (S); total G | sarissa and shield are upper-limb (U) | Not specified (G) | Low |
| Roman legionary, shield + mail + pilum | 22 to 23.5 (D from S items) | scutum 10 (U) plus pilum 1 to 2.5 (U) ≈ 11 to 12.5 | Tunic plus mail (U) | Medium for shield and mail, low for total |
| Roman legionary, full kit | at least 20 (S, Bar-Kochva via secondary) | G | Tunic, mail, caligae (G) | Low |
| Plate harness, 15th century (full) | 15 to 25 (S, James 2003) | G (arm and leg harness split not found) | Arming doublet, mail or padding under plate (G) | Medium for total, low for split |
| Jousting harness | up to 50 (S, uncited) | G | as above | Low |
| Mail hauberk (lorica hamata proxy) | about 11 (S, uncited) | G (sleeve share G, shoulder-weighted per S) | Padded arming garment (G) | Low to medium |
| Padded gambeson or jack | G | G | Itself the body layer | None (mass not found) |
| Napoleonic line infantry, musket only | 3.95 to 4.59 (S) | Musket in hands and arms (U) | Wool uniform, greatcoat (G) | High for musket mass |
| Napoleonic line infantry, full march load | G (musket + pack + 60-round box + shako + bayonet + water: not sourced) | G | Wool uniform, greatcoat, shako (G) | None for total |
| Cuirassier (cuirass + helmet + boots) | G | G | Buff coat, boots (G) | None |
| English archer, Agincourt-era | G | G | Jack or padded coat (G) | None |
| Celtic / Gallic warrior | G | G | Not specified (G) | None (use Roman as upper-bound proxy only, U) |

---

## 8. Gaps and next steps

- **Dendra breakdown.** Fetch the supplementary S1 File from the Flouris 2024 article for S9 Fig (per-component masses). This is the single most useful missing item for the hoplite entry.
- **Roth 2009, *The Logistics of the Roman Army*.** The brief names it as the source for legionary carried load. Not accessed. Needed for the marching-load split and the lorica segmentata, galea, gladius and ocrea masses.
- **Askew 2011 and Williams 2010.** Needed for plate harness part masses. Also the Royal Armouries and Met collection records (the Met record returned 429; retry later).
- **Limb-borne fractions.** No source in this session gives a measured split of load between limbs and torso. The simulator should take these as explicit parameters, not as sourced values. A candidate method is to load each item to its carrier (shield and weapon to arms, greaves to legs, mail to shoulders per DeVries and Smith, pack to torso); a source for that split is still needed.
- **Napoleonic kit.** Bayonet, pack, greatcoat, water bottle and cartridge box masses need a period regulation or a museum record. Not searched.
- **Celtic and Agincourt-era kit.** Not searched.

## Files

- Output: `/home/user/epic-battle-sim/docs/research/params/armour_masses.md` (this file). No other file edited; nothing committed.
