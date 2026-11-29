# Special Units, Antiquity to 1815: Research for the Battle Simulation

Scope: war elephants, scythed chariots, field artillery engines, early gunpowder, camels and horse-fear, heavy cavalry and horse archers, and the field-relevant part of siege machines. Sieges themselves are out of scope.

Confidence tags used below: **[S]** supported by a source I could read or a well-established secondary summary; **[P]** plausible but mainly from memory or modelling judgement; **[X]** a number I could not verify and that the simulation should treat as a tunable placeholder.

Research note: the searches run for this document returned mostly secondary sites (Wikipedia, historynet, worldhistory.org) and only summaries of the primary texts. Primary-text references below (Arrian, Polybius, Livy, Plutarch, Xenophon, Vegetius, Herodotus) are given so they can be checked in a Loeb or Perseus translation. Where a source was not read directly, this is stated.

---

## 1. War elephants

**Types and sourcing [S].** Asian (Indian) elephants were larger, more trainable, and the mainstay of Indian, Seleucid, Ptolemaic and Carthaginian-era armies. African forest elephants (used by Carthage and Ptolemaic Africa) were smaller, harder to train, and less reliable in formation. Polybius and Livy both describe Hannibal's Zama elephants as the less controllable kind. Sources: Battle of Zama overview, https://en.wikipedia.org/wiki/Battle_of_Zama; Livy 30.33 and Polybius 15.9 (primary, not read here).

**Numbers per front [S/X].** Hydaspes (326 BC): Porus fielded roughly 85 to 200 elephants; ancient totals differ widely (Arrian, Diodorus, Curtius). Ipsus (301 BC): Seleucus had several hundred elephants against roughly 70 for Antigonus (Plutarch, *Demetrius* 28-29, primary, not read here). Zama (202 BC): about 80 elephants (Polybius 15.9). Treat front-line counts as 20 to 80 per army for most battles, with 100-plus only in Indian or Seleucid armies.

**Crew and tower [S/P].** An Indian war elephant carried a driver (mahout, *ankusha*-holder) and typically 2 to 4 fighters in a howdah or on the neck, usually archers and javelin men. The mahout's ankus (goad) and a chisel or mallet were carried; the chisel was used to kill the animal if it went mad (Ancient accounts, e.g. Arrian on Hydaspes, primary).

**Speed [X].** Walking pace is roughly 1.2 to 1.5 m/s. Charge pace in the sources is described as a lumbering run; a modelling value of 2.5 to 4 m/s over short distances is reasonable. Do not use top-speed claims from popular sources without a primary citation.

**Effect on horses [S/P].** Horses unaccustomed to elephants panic at smell, sound and sight. Hydaspes: Alexander's horses were reported to be unsettled by the elephant line; Ipsus and the Seleucid elephant corps were effective partly because enemy cavalry would not stand. Model this as a fear-radius effect (see parameters) rather than a casualty effect: elephants mostly cause routing and refusal, not direct kills, against cavalry.

**Effect on infantry [P].** Elephants are most lethal against infantry in open ground and against formations that cannot open lanes. Direct kills by trampling and tusk are the main effect; panic spreads along the front.

**Vulnerability [S/P].** Elephants are vulnerable to javelins and incendiary and sharp-tipped missiles aimed at the trunk, eyes, and mahout. Hannibal's Zama force lost its elephant corps when the Roman skirmishers and trumpets disrupted them. Model a vulnerability multiplier of x2 against javelin and skirmish fire (the proposed value from the brief), with an additional driver-kill rule: a dead mahout means the elephant has a high chance to go out of control.

**Zama lanes and trumpets [S, secondary].** Scipio left lanes through his manipular formation and hid them with skirmishers; the trumpets and shouting unsettled the elephants, several of which turned and charged Hannibal's own infantry. Sources: https://www.historynet.com/conquer-die-hannibal-vs-scipio/ and https://www.thecollector.com/battle-of-zama-scipio-save-rome/. The primary passages are Polybius 15.12-14 and Livy 30.33-34. The search did not return the primary text, so the exact wording is unverified.

**Rampage rate [P/X].** There is no reliable count of how many elephants ran amok in a given battle. Modelling guidance: a wounded, unmanned or panicked elephant has a per-minute rampage chance that rises with wounds and falling morale. Parameter values below are placeholders.

**Casualties caused [X].** Estimate 2 to 6 men per minute killed by one elephant in contact with an unprepared infantry unit. This is a placeholder, not a sourced figure.

---

## 2. Scythed chariots

**Numbers and use [S/X].** Gaugamela (331 BC): roughly 200 Persian scythed chariots (Arrian 3.13; Curtius gives about 100; sources disagree). Cunaxa (401 BC): Xenophon (*Anabasis* 1.8) describes Persian chariots with scythes; the count is uncertain. Magnesia (190 BC): Antiochus' chariots were broken up by Eumenes' light troops (Livy 37.41, primary, not read here).

**Effectiveness [S/P].** Chariots were most dangerous against infantry in a close, unbroken line and against units that did not stand firm. They were routinely defeated by the simplest counter: opening lanes in the line and letting chariots run through, then killing crews and horses from the flanks (Alexander's practice at Gaugamela; Xenophon's Greeks at Cunaxa). Chariot horses that were shot or fell in lanes became a hazard to their own side.

**Counters [P].** (a) Open files or lanes; (b) skirmishers and javelins aimed at horses; (c) cavalry flank attacks; (d) fire from light troops to panic the horses before contact. Model chariots as high-fear, low-kill-rate units that fail against formations which open lanes or have light troops.

---

## 3. Field artillery engines

**Types [S].** Greek and Roman engines: the *ballista* (torsion bolt-thrower, the largest), the *scorpio* (a smaller torsion bolt-thrower, the one the brief calls cheiroballistra in its hand-held form), and the *onager* (a late torsion or arm-thrower stone-thrower). Marsden's *Greek and Roman Artillery* (1969 and 1971) is the standard reference: https://en.wikipedia.org/wiki/Greek_and_Roman_artillery and https://www.worldhistory.org/article/649/roman-artillery/.

**Legion complement [S/X].** Vegetius 2.25 gives roughly ten onagri and about 55 scorpiones per legion (primary, not read here; check the Loeb or Perseus text before relying on it). The brief's figure of about 60 is consistent with that.

**Range [S/X].** A secondary source gives a scorpio shot of 7 to 10 lb at about 300 yards; a generic ballista maximum about 460 m. Effective range against personnel was much shorter. Use 150 to 300 m effective range for the scorpio and 250 to 400 m for the heavier ballista in the simulation.

**Rate of fire [X].** Modern reconstructions suggest a heavy engine fired one shot every few minutes; a light scorpio could manage one or two shots a minute. One unreliable source claims 3 to 4 shots a minute for a rapid-fire field piece, but it does not identify the engine, so do not use that number for the ballista.

**Accuracy [S/X].** The best evidence is archaeological: at Hod Hill (Roman invasion of Britain, AD 43-44), eleven bolts landed in a roughly 10 m circle on one hut, four of them in about 3 m, from an estimated 170 m. This is a single site and represents a good crew at a fixed target. Field accuracy against moving formations is far lower.

**Morale and field effect [P].** Engine fire in a battle mostly disrupts formations and kills a few men per volley. Its main value in a field battle is psychological and in breaking up massed infantry before contact. Model the effect as a small per-minute casualty rate with a morale bonus against units that are stationary.

---

## 4. Early gunpowder (15th to 17th century)

**Field artillery [S/X].** Culverin, saker and falconet are the standard names for light field guns: the falconet (about 1 lb shot), the saker (about 5 lb), and the culverin (roughly 15 to 18 lb in mid-16th-century specifications). Rates of fire for these guns were slow, around one shot every few minutes with sponge, load and sight. Confirm the weights against a period table before the sim relies on them.

**Arquebus and matchlock [S/X].** Humfrey Barwick (late 16th century) gives an arquebus cycle of about 40 seconds, with an effective volley range of 240 yards and accurate fire at about 120 yards against a standing man. Source: the Barwick reference cited in https://brewminate.com/arquebus-long-guns-in-the-late-medieval-and-early-modern-eras/. Other sources give 20 to 60 seconds per shot in practice. A handbook-style figure of 1 to 3 shots per minute is unsourced and is roughly consistent with the range above.

**Hit rates [S/X].** Modern tests on surviving 16th to 18th century firearms (Styria armoury, Graz, 1988-89) showed that smoothbore matchlocks at field range had hit probabilities that were close to random chance; pistols at 30 m did much better (reported as about 85 to 99 per cent). Source: https://firearmshistory.blogspot.com/2016/01/effectiveness-of-old-firearms-i.html (a blog summary of those tests, so treat as secondary). Field hit rates against formed infantry at 100 m should be modelled as low: about 1 to 3 per cent per shot against a single man, rising sharply in massed volleys against a dense target.

**Pike and shot [P].** Mixed formations of pike and shot are typical from the late 15th century. Ratios of roughly 1 pike to 1 shot (Swiss and Landsknecht style) and later 2 to 1 (Spanish tercio, pikes to shot near 1:1 with arquebusiers often on the flanks). Shot units fire by volley; the pike block mainly absorbs charges.

**Caracole [P].** The caracole (cavalry wheeling to discharge pistols and return) appears in the mid-16th century Reiter tradition. Its effectiveness is strongly disputed; contemporary and modern evidence suggests it was usually ineffective against steady infantry. Model the caracole as a low-impact pistol volley (small casualty rate, moderate morale effect against unsteady troops).

**Wagon forts (Hussites) [P].** Hussite forces used wagon laagers (*Wagenburg*) and wagon barricades; the Hussite victories at Vítkov (1420) and later field battles are commonly cited. Wagons provided a fixed fire base for handguns and crossbows and channelled cavalry charges. In the simulation, a wagon fort is a terrain/obstacle element with a high defensive modifier against cavalry and a low modifier against artillery.

---

## 5. Camels, heavy cavalry and horse archers

**Horse fear of camels [S].** Herodotus 1.80 describes Cyrus's camels causing the Lydian cavalry at Thymbra (546 BC) to panic from the smell and appearance of the camels. Sardis (546 BC) is the context. Model camels as a fear element against horses, similar to elephants but with lower casualty output.

**Carrhae (53 BC) [S].** Plutarch, *Crassus* 25: Surena brought about 1,000 camels loaded with arrows to resupply his horse archers. Source (secondary, chapter reference from the search): https://cts.perseids.org/read/greekLit/tlg0007/tlg039/perseus-eng2/25.1-25.12. The point for the simulation: sustained horse-archer fire is limited by arrow supply, and a supply train raises sustained rate of fire substantially.

**Parthian shot and horse archer fire [S/P].** Horse archers used shooting-while-retreating and pursued with wheeling fire. Rate per archer roughly 4 to 6 aimed arrows a minute at 80 to 150 m, with much lower hit rate per arrow against armoured targets. Plutarch's description of Parthian arrows fracturing armour (*Crassus* 24) indicates penetration at short range, which is a modelling point for armour multipliers.

**Heavy cavalry (cataphracts, clibanarii) [S/P].** Heavily armoured lancers (clibanarii and Roman cataphracts) are most effective in close shock charges. Adrianople (378) is the classic Roman defeat involving heavy cavalry and infantry breakdown. Model armour factors separately for horse and rider (see the parameters table).

---

## 6. Siege machines in field battle (brief)

Only the field-relevant aspects matter here. Rams, towers and trebuchets are out of scope for siege mechanics. In a field battle that includes a fortified position, the relevant parameters are: fixed artillery rate of fire, defender's cover factor, and whether assaulting infantry must cross a ditch or palisade. Treat fortified positions as a terrain modifier, not as a separate engine.

---

## Simulation parameters

**Caveat.** Values marked [S] have a source above. Values marked [P] or [X] are placeholders for tuning and should not be presented as historical fact. Every number here should be checked against the relevant primary text before the simulation is validated.

### Table A: Unit parameters

| Unit | Speed (walk / charge, m/s) | Frontage per unit (m) | Melee factor (vs. infantry) | Fear radius (m) | Fear effect on horses | Vulnerability to javelin/skirmish | Status |
|---|---|---|---|---|---|---|---|
| War elephant (Indian) | 1.3 / 3.0 | 20 | 3.0 | 150 | Panic check each minute; 60% chance of route per minute within radius if horses unfamiliar | x2 | [P] |
| War elephant (African) | 1.2 / 2.5 | 20 | 2.5 | 150 | As above, 80% unfamiliar-horse panic | x2 | [P] |
| Scythed chariot | 5 / 8 | 15 | 2.0 (only in open lanes) | 60 | Panic 20% per minute | x2.5 (horses) | [X] |
| Camel (armed) | 1.0 / 1.8 | 10 | 0.8 | 80 | Panic 40% per minute | x1.5 | [P] |
| Heavy cavalry | 1.5 / 5 | 25 | 2.5 | 0 | None | x1.0 | [P] |
| Horse archer | 1.5 / 4 | 25 | 0.6 (melee); missile factor as below | 0 | None | x1.0 | [P] |
| Wagon fort (per wagon block) | 0 | 30 | defensive only | 0 | n/a | x0.5 vs. missiles | [P] |

### Table B: Engines and missile units

| Engine | Range effective (m) | Rate of fire (shots/min) | p_hit vs. formed infantry (per shot) | Morale effect | Status |
|---|---|---|---|---|---|
| Scorpio (light torsion) | 150-300 | 1-2 | 0.02-0.05 | Small disruption, +2 morale stress per hit | [S/X] |
| Ballista (heavy torsion) | 250-400 | 0.3-0.5 | 0.01-0.03 | Medium disruption | [S/X] |
| Onager (stone) | 150-250 | 0.2-0.3 | 0.02 (area) | Area effect | [X] |
| Falconet | 200 | 0.5-1 | 0.01 | Low | [X] |
| Saker | 300 | 0.3-0.5 | 0.02 | Medium | [X] |
| Culverin | 400 | 0.2-0.3 | 0.02 | Medium-high | [X] |
| Arquebus (volley) | 120-240 | 0.7-1.5 | 0.01-0.03 per shot at 100 m; higher in volley | Medium | [S/X] |
| Horse archer | 80-150 | 4-6 | 0.02-0.05 vs. unarmoured; 0.005-0.01 vs. armoured | Low | [P] |
| Pistol (caracole) | 10-30 | 1 | 0.05-0.10 | Low-medium | [X] |

### Table C: Vulnerability and rampage

| Quantity | Value | Basis |
|---|---|---|
| Elephant vs. javelin/skirmish | x2 | Brief; supported qualitatively by Zama [S] |
| Elephant driver killed | Immediate loss of control check, 50% per minute | [P] |
| Chariot horse hit | Chariot stops, 100% | [P] |
| Rampage probability, elephant | base 0.02/min when unhurt; add 0.05/min per wound-fraction (0 to 1) above 0.3; add 0.03/min if morale below 0.4; cap at 0.4/min | [X] |
| Rampage probability, maddened (chisel or wound above 0.8) | 0.2 per min | [X] |
| Rampage direction | Random 0.5 back into own lines if engaged by own infantry; 0.5 toward enemy | [P] |

### Formulas

Casualties per minute for a unit in range of an engine:

    casualties_per_min = rate_of_fire × p_hit × men_per_shot_target × formation_factor

where `formation_factor` is 1.0 for a loose line, 0.6 for a deep block in cover, and 1.4 for a stationary block inside the effective range.

Fear check for horses within the fear radius, each minute:

    p_panic = base_fear × (1 - horse_training) × (1 - cover)

with `base_fear` from Table A and `horse_training` 0 for unfamiliar horses, 0.5 for experienced cavalry.

Elephant rampage each minute:

    p_rampage = min(0.4, base + a·max(0, wound_frac - 0.3) + b·max(0, 0.4 - morale))

with `base = 0.02`, `a = 0.05`, `b = 0.03` (all placeholders).

Vulnerability application:

    effective_damage = raw_damage × vuln_multiplier(attack_type, unit)

with the elephant x2 for javelins and skirmish fire taken from the brief.

---

## Source list

- Battle of Zama overview: https://en.wikipedia.org/wiki/Battle_of_Zama
- Zama, trumpets and lanes (secondary): https://www.historynet.com/conquer-die-hannibal-vs-scipio/ ; https://www.thecollector.com/battle-of-zama-scipio-save-rome/
- Greek and Roman artillery: https://en.wikipedia.org/wiki/Greek_and_Roman_artillery ; https://www.worldhistory.org/article/649/roman-artillery/
- Carrhae and Plutarch *Crassus* 25: https://cts.perseids.org/read/greekLit/tlg0007/tlg039/perseus-eng2/25.1-25.12
- Parthian warfare overview: https://www.worldhistory.org/Parthian_warfare/
- Arquebus history (Barwick): https://brewminate.com/arquebus-long-guns-in-the-late-medieval-and-early-modern-eras/
- Firearms effectiveness (Styria tests, blog summary): https://firearmshistory.blogspot.com/2016/01/effectiveness-of-old-firearms-i.html
- Primary texts to verify (not read): Herodotus 1.80; Xenophon *Anabasis* 1.8; Arrian 3.13 and 5.x; Polybius 15; Livy 30 and 37.41; Plutarch *Demetrius* 28-29; Vegetius 2.25.

## Open items

- Rates of fire for the scorpio and ballista need a primary-text check (Marsden's reconstructions).
- Elephant counts at Hydaspes and Ipsus differ between sources; choose one and note the choice.
- The 1-3 shots/min arquebus figure and the Boise handbook numbers are unsourced and should not be used without verification.
- The rampage model is entirely a modelling placeholder; no period source gives a rampage rate.
