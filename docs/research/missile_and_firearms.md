# Battlefield effectiveness of pre-modern missile and black-powder weapons

Purpose: parameters for the aggregate casualty model (shooters x rate x P(hit | range) x lethality x modifiers).

Confidence legend used below:
- **[S]** a source I found and checked in search results (secondhand unless stated)
- **[M]** from general historical knowledge, not verified in this pass
- **[E]** my estimate built from the above; treat as a modelling assumption to tune

Overall caveat: primary data for hit probability in battle is thin for every period. Most published figures are trial-range numbers, not battle outcomes. The model should separate "trial P(hit)" from a "battle factor" that discounts it for fear, smoke, cover, and target movement.

---

## 1. Bows and other archery

### 1.1 English longbow

- **Draw weight.** Estimates range from about 80 lbf to over 130 lbf. Mary Rose bows average roughly 150-160 lb [S, Wikipedia/medievalists.net summaries]. Use 100-150 lbf for a field-capable archer [E].
- **Rate of fire.** Trained archers are commonly given about 10 aimed shots per minute, with some sources claiming 10-12 [S, warfarehistorynetwork / historiascripta summaries]. Sustained battlefield rate is lower because of fatigue and the need to gather arrows [E: 6-8/min].
- **Range.** Effective 150-200 m for massed fire, maximum about 250-300 m [M, consistent with the 200-300 m brief].
- **Arrow supply.** A sheaf is conventionally 24 arrows; archers in campaign carried more, and the ground was scavenged at Agincourt and Crécy [M]. Assume 24-60 arrows per archer per engagement [E]. Exhaustion at 10/min is about 2.5-6 minutes of fire, which matters for the supply cap in the model.
- **Penetration.** Contemporary and modern accounts disagree. Some say the bow could not penetrate armour reliably; others say it could hurt mail-armoured men at moderate range [S, medievalists.net / scienceinsights summaries]. No reliable mail-specific penetration figure was found. Treat as: unarmoured body hit lethal at high probability; mail hit serious at under 100 m; plate rarely penetrated except by close-range hits to weak points [E].
- **Battlefield results.** At Crécy and Agincourt, massed longbow fire disrupted and killed large numbers of men and horses; Agincourt losses to the French are dominated by men pinned in a narrow field and by arrows plus melee [M]. Quantitative sub-results are not established; do not calibrate lethality from these alone.

### 1.2 Composite bow (Scythian / Persian / Parthian)

- **Draw weight.** Scythian replica work challenges the older view of low draw weights: replicas near 55 kg and makers reporting over 45 kg [S, History Hit / Karpowicz and Beever summaries]. Persian long bows are the weakest-documented; one estimate exceeded 70 lb is secondhand [S, low confidence]. Egyptian replica at 28.8 kg and Parthian-era reconstructions at 60-70 lb give a comparison range [S].
- **Rate and range.** Rate 6-12 aimed/min for trained archers [M]. Effective 150-200 m, maximum 300+ m [E].
- **Penetration.** Composite limbs store more energy, supporting heavier arrows and better penetration [S, Springer/UCL reviews; physics reasoning]. A 2007 reconstruction tested points against a Roman scutum and a Persian cane-and-leather shield; long oval points were best for breaking structure [S, summary only].
- **Lethality note.** Small barbed Scythian heads were lethal only at vital areas [S, History Hit]. Use a lower lethality per hit for unarmoured-body hits than for longbow arrows of similar weight [E].

### 1.3 Crossbow

Not researched in this pass. Use [M]: rate 1-2 bolts/min for a loaded crossbow, effective 80-120 m, maximum about 250 m, stronger penetration per bolt than longbow at equal range (heavier, slower) [M]. Mark all as low confidence.

### 1.4 Sling

Not researched in this pass. Use [M]: shots per minute 4-8, effective 50-100 m, lead bullets lethal to unarmoured heads [M]. Low confidence.

### 1.5 Javelin and pilum

- **Pilum range.** Experimental results put a maximum of about 33 m, with effective range about 15-20 m [S, Wikipedia / unrv summaries]. A claim of 40-50 m for the lighter form is from a forum and should not be used [S, low confidence].
- **Weight trade-off.** Lighter pila fly farther; heavier pila penetrate better [S].
- **Shield effect.** The barbed/narrow shank design meant a penetrated shield was usually difficult to wield and often discarded [S, unrv summary]. Model as: a hit on a shield is a disruption event (shield-disabled flag), not a casualty; a hit on an unshielded target is lethal at a moderate probability [E].
- **Use.** One pilum per man was thrown on approach, sometimes two. Model as a single volley of 1-2 missiles at 15-20 m [M].

---

## 2. Muskets (smoothbore, flintlock)

### 2.1 Brown Bess / Charleville

- **Rate of fire.** Battlefield rate about 2-3 rounds/min [S, historyofwar.org]. Drill rates of 4-5/min are not battle rates [M].
- **Trial P(hit) by range.** The widely repeated figures are: about 60% at 75 yards, 40% at 150 yards, and 25% at 225 yards for a battalion-sized target [S, Armchair General / Chandler citation]. I could not trace these to a primary Prussian report, and a reader comment on another page gives a different metric/yard reading. Use these as an upper bound for a "trial" target, not for battle [E].
- **Battle reality.** Hughes, *Firepower* (1997) is the likely secondary source for battle-level low hit rates, but I did not verify its tables [M]. The popular consensus is that battle hit rates were a few percent at typical ranges, though this is contested [M].
- **Effective range.** About 50-100 yards for aimed effect; combat effect up to about 150 yards; beyond 200 yards largely random [M, widely repeated].
- **Lethality per hit.** A hit on a man is lethal or disabling at a high rate at close range [M]. Use 0.3 per hit as a rough aggregate [E].
- **Ammunition.** 60 rounds carried per man [M].
- **Misfire rate.** Popular sources cite 20-40% for the Brown Bess and roughly 1 in 5 or 6 for Waterloo [S, historyofwar / popular sources, unsourced]. Treat as unverified. A flint/pan mechanism is plausibly affected by damp [S, forum explanation].
- **Fouling.** Fouling accumulated over a sustained action and caused misfires and hang-fires; rain-soaked musket reloads required cleaning [S, popular source]. Model as a rate-decay term over the engagement [E].

### 2.2 Smoke

Black powder produced heavy smoke that limited visibility and aimed fire [M]. Model smoke as a visibility factor reducing aimed P(hit) for shooters beyond about 50 m, and as a morale/confusion factor for the target [E]. No quantitative smoke-to-hit data was found.

### 2.3 Rain multiplier

- Flintlock misfire under rain: anecdotal and unverified multiplier of 1.5-2.5 on the base misfire rate [E].
- Waterloo rain is widely cited as a factor, but no study was found [M].

---

## 3. Rifles

### 3.1 Springfield Model 1861 rifle-musket

- **Rate of fire.** 2-3 rounds/min [S, Wikipedia].
- **Effective range.** About 200-400 yards generally; reliable hits on a man-sized target to 500 yards in skilled hands [S, Wikipedia]. A second source gives 100-400 yards effective and 900-1000 yards maximum [S, CivilWarTalk].
- **Battle reality.** Hit rates were poor. One South Carolina officer estimated about 1 in 400 shots produced a hit, and a target practice gave 4 hits out of 160 [S, Rifles in the American Civil War, anecdotal]. These are not a usable statistical basis but they do indicate that battle P(hit) was far below trial values.
- **Engagement range.** Griffith argued average engagement distances barely changed from Napoleonic ranges (his figure for British forces in Spain was about 75 yards). Hess, cited in reviews, gives Gettysburg average about 200 yards [S, Schulte review and cfspress]. For the simulation, use 100-200 yards as the modal engagement range [E].
- **Lethality per hit.** Assume 0.3 per hit at these ranges, because rifle-musket hits were heavier than smoothbore [E].
- **Ammunition.** Cartridge boxes held about 40 rounds, so 40-60 per man including reserves [M]. Confirm before use.

### 3.2 Griffith's argument

Griffith's *Battle Tactics of the Civil War* (publication year cited inconsistently as 1986-1989) argues that the rifle's extended range was largely theoretical in battle [S]. Reviewers say the method is anecdotal and may underweight the rifle's effect from earthworks [S, Schulte review]. Use Griffith's view as the low-end scenario and Hess's as the high-end [E].

---

## 4. Artillery

### 4.1 Napoleonic roundshot (6, 9, 12-pdr)

- **Rate.** About 2 roundshot per minute in battle [S, historyofwar.org].
- **Range.** Effective roundshot range about 800 yards, with bounce and graze extending far beyond the point of impact [S, historyofwar summary]. A warning in the same source says artillery firepower is often overestimated at long range [S].
- **Ground effect.** One bounce on dry ground could kill many men; wet ground stops the shot [S, popular source]. Model as a ground-state multiplier: dry 1.3, normal 1.0, wet 0.6 [E].
- **Casualties per shot.** I did not find a checked figure for casualties per roundshot through a column or line. Dupuy's and Engels's casualty data were not reachable in this pass [S, no figures]. Use an estimate of 0.2-0.5 casualties per roundshot against a line, and 0.5-1.5 against a dense column with rank depth, both as very low-confidence [E].
- **Ammunition.** One account reports a French corps using 2,600 roundshot and 400 canister in 30 minutes [S, Kiley 2004 citation via secondary]. That is per-corps expenditure, not per gun.

### 4.2 Canister

- **Range.** Most effective up to about 200-400 yards; smaller smoothbore case shot effective to roughly 600-700 yards [S, Wikipedia and NPS summaries].
- **Load.** A French 12-pdr canister held 27 1.5-inch balls [S].
- **Casualties per round.** The Reddit-level estimate that canister was the only round consistently inflicting more than one casualty per round is not reliable [S, low confidence]. Use 2-5 casualties per canister round at 100-200 yards against massed troops, dropping to 0.5-1 at 300-400 yards [E, low confidence].
- **Rate.** About 3 canister per minute [S, historyofwar].

### 4.3 Howitzer shell

Not researched in this pass. Use [M]: rate 1-2/min, effective 1,000-1,500 m, lethality per shell 0.2-0.5 depending on fragment pattern and fuse [E].

### 4.4 American Civil War artillery

- **Share of casualties.** Sources conflict: one medical-history site gives about 12% for artillery against gunshot wounds [S, civilwarmed.org]; a forum post gives about 6% [S, low confidence]. Use 6-12% of battlefield casualties as the range, with the lower end for infantry-dominated battles [E].
- **Canister.** Most lethal round at close range [S].
- **Rate.** Not separately verified; use 1-2 rounds/min for field guns [M].

### 4.5 Artillery target-density multipliers

These are estimates. No checked data was found.

| Target formation | Multiplier on casualties per round | Basis |
|---|---|---|
| Line, 2-3 ranks | 1.0 | reference [E] |
| Column, 8+ ranks deep | 1.5 | roundshot penetrates files [E, M] |
| Square | 0.8 | compact but front-facing [E] |
| Skirmishers, dispersed | 0.2 | low density per round [E] |
| Behind earthwork / prone | 0.3-0.5 | cover [E] |

---

## 5. Target formation and cover modifiers (infantry fire)

| Formation | Multiplier on infantry P(hit) | Basis |
|---|---|---|
| Line | 1.0 | reference [E] |
| Column | 1.3 | more files and depth per aimed volley [E] |
| Square | 1.2 | [E] |
| Skirmishers | 0.4 | small, dispersed targets [E] |
| Prone or behind cover | 0.5 | [E] |
| Elevated (fire from higher ground) | +10% per 10 m height difference, capped | [E, M] |

---

## 6. Simulation parameters

Columns: effective range (E) and maximum range (X) in metres; shots per minute in battle; P(hit) as a trial value against a standard close-order target by range band; battle factor to apply to trial P(hit); lethality per hit; penetration; ammo per man; smoke; rain misfire multiplier. "Trial" P(hit) is the number to multiply by the battle factor.

| Weapon | E (m) | X (m) | Shots/min | P(hit) trial, bands 0-100 / 100-200 / 200-300 m | Battle factor | Lethality per hit | Penetration | Ammo/man | Smoke | Rain misfire x |
|---|---|---|---|---|---|---|---|---|---|---|
| Longbow | 150-200 | 250-300 | 6-8 battle, 10 aimed | 0.35 / 0.15 / 0.05 [E] | 0.5 | 0.15 unarmoured, 0.05 mail, 0.02 plate [E] | Mail at under 100 m; plate rarely [S/E] | 24-60 arrows [E] | 0 | 1.0 (bowstring and fletching: accuracy x0.9 in rain) [E] |
| Composite bow | 150-200 | 300+ | 6-12 aimed | 0.35 / 0.15 / 0.05 [E] | 0.5 | 0.12 unarmoured [E] | Good vs shields; mail plausible [S/E] | 30-60 arrows [M] | 0 | 1.0 [E] |
| Crossbow | 80-120 | ~250 | 1-2 | 0.4 / 0.2 / 0.05 [M/E] | 0.6 | 0.15 [E] | Strong vs mail at short range [M] | 20-30 bolts [M] | 0 | 1.0 (string wet) [E] |
| Sling | 50-100 | ~150 | 4-8 | 0.2 / 0.05 / 0 [M/E] | 0.5 | 0.1 [E] | None [M] | 50+ [M] | 0 | 1.1 [E] |
| Pilum | 15-20 | 33 | 1 volley per man | 0.3 / 0 / 0 [E] | 0.6 | 0.15 unshielded [E] | Shield disable, not casualty [S] | 1-2 [S] | 0 | 1.0 [E] |
| Brown Bess musket | 75-150 | ~200 (random beyond) | 2-3 battle, 4-5 drill | 0.60 / 0.40 / 0.25 [S, upper bound] | 0.1-0.3 [E, M] | 0.3 [E] | None | 60 [M] | High per volley [M] | 2.0 (range 1.5-2.5) [E] |
| Springfield 1861 rifle-musket | 180-370 | 820-915 | 2-3 | 0.35 / 0.20 / 0.12 at 100/200/300 m [E] | 0.3 [E] | 0.3 [E] | None | 40-60 [M] | High [M] | 1.2 (percussion caps help) [E] |
| Roundshot (12-pdr) | ~730 (bounce) | ~1,000+ | 1-2 | Hits per shot vs line: 0.2-0.5 casualties [E] | Ground state 0.6-1.3 [E] | 0.2-0.5 per casualty-producing hit [E] | Bounce and graze [S] | Per gun, 100-200 [M] | None [M] | 1.0 (ground-dependent) [E] |
| Canister (12-pdr) | 180-365 | 600-700 (case shot) | 2-3 | 2-5 casualties/round at 100-200 m, 0.5-1 at 300-400 m [E] | Apply formation multiplier | Per ball hit 0.3 [E] | None | 30-60 rounds per gun [M] | High [M] | 1.0 [E] |
| Howitzer shell | 1,000-1,500 | ~2,000 | 1-2 | 0.2-0.5 casualties per shell [E] | Ground 0.8-1.2 [E] | 0.3 [E] | Fragment [M] | Per gun [M] | Moderate [M] | 1.0 [E] |

Smoke column: qualitative only. Model as visibility factor on aimed fire beyond 50 m, plus morale/confusion on the target [E].

Rain misfire column: applies to flintlock weapons only, as a multiplier on the base misfire rate. Base misfire rate for Brown Bess is unverified at 0.20-0.40 [S/M]. Rifle-musket caps are more robust [E].

Target-density multipliers: see sections 4.5 and 5.

---

## 7. Key gaps and what to fix first

1. **Hughes, Firepower (1997)**, the best candidate for battle-level musket hit rates, was not accessed. Obtain and check the table. Highest priority.
2. **Dupuy and Engels casualty data** for artillery per-shot casualties were not reached. Current artillery numbers are low-confidence.
3. **Longbow penetration against mail** has no reliable figure. Consider a separate calibration from experimental archaeology literature.
4. **Misfire rates** for Brown Bess and Waterloo rain are unverified popular claims.
5. **Ammunition per soldier** for the rifle-musket period was not found.
6. **Griffith and Hess** disagree on engagement range (75 vs 200 yards). Run both as scenarios.

## 8. Sources

Checked in this pass (secondhand summaries unless noted):

- Armchair General, "Modeling accuracy of Napoleonic musketry" (2022): https://the-armchair-general.blogspot.com/2022/04/modeling-accuracy-of-napoleonic-musketry.html
- Bernard Cornwell Q&A, musket accuracy thread: https://www.bernardcornwell.net/questions/5974/
- Hughes, *Firepower: Weapons Effectiveness on the Battlefield, 1630-1850* (1997), review at HistoryNet: https://historynet.com/book-review-firepower-weapons-effectiveness-on-the-battlefield-16301850-major-general-bp-hughes-mh/
- Griffith, *Battle Tactics of the Civil War* (1986-1989, edition unclear), via Schulte review: https://brettschulte.net/CWBlog/2008/12/21/review-the-rifle-musket-in-civil-war-combat
- Civil War battle ranges, CFS Press: https://www.cfspress.com/sharpshooters/battle-ranges.html
- Springfield Model 1861, Wikipedia: https://en.wikipedia.org/wiki/Springfield_Model_1861
- *The Rifle Musket in Civil War Combat* (MIT Press): https://mitpressbookstore.mit.edu/book/9780700623839
- English longbow, Wikipedia: https://wikipedia.com/wiki/English_longbow
- Medievalists.net, "Why was the longbow so effective": https://www.medievalists.net/2015/10/why-was-the-longbow-so-effective/
- Warfare History Network, Al Hemingway, "Medieval weapons: the English longbow": https://warfarehistorynetwork.com/medieval-weapons-the-english-longbow/
- Reassessing the evidence for the composite bow in ancient Eurasia (UCL): https://discovery.ucl.ac.uk/id/eprint/10216659/1/Reassessing%20the%20Evidence%20for%20the%20Composite%20Bow%20in%20Ancient%20Eurasia.pdf
- History Hit, "Why was the Scythian bow so effective?": https://www.historyhit.com/why-was-the-scythian-bow-so-effective/
- Book and Sword, "How heavy were Iron Age bows? Part 2" (2022): https://www.bookandsword.com/2022/09/17/how-heavy-were-iron-age-bows-part-2/
- Pilum, Wikipedia: https://en.wikipedia.org/wiki/Pilum
- UNRV, "What is a pilum?": https://unrv.com/military/pilum.php
- Napoleonic artillery, historyofwar.org: https://www.historyofwar.org/articles/weapons_artillery_napoleonic.html
- Canister shot, Wikipedia: https://www.Wikipedia.org/wiki/Langrage
- Napoleonic artillery ammunition, napoleonguide.com: https://napoleonguide.com/artillery_ammo.htm
- Brown Bess, historyofwar.org: https://www.historyofwar.org/articles/weapons_brown_bess.html
- Civil War artillery effects, Civil War Medicine: https://www.civilwarmed.org/effects-of-artillery/
- Canister and grape, HistoryNet: https://historynet.com/?p=13761990
- Gettysburg artillery placements, Civil War Trust/battlefields.org: https://www.battlefields.org/learn/maps/gettysburg-artillery-placements-july-3-1863

Not reached: Dupuy, *Understanding War*; Engels, *Alexander the Great's Artillery*; Rothenberg, *The Art of War in the Age of Napoleon*; Digby Smith, *Napoleonic Wars Data Book*; the period British drill regulations.

## 9. Uncertainty summary

- Trial P(hit) figures (Prussian/60-40-25) have a traceable chain of citations ending at unverified secondary sources. Medium-low confidence.
- Battle factors (0.1-0.6) are my estimates. Low confidence; most important parameter to calibrate against a battle record.
- Artillery per-shot casualties are the weakest set. Low confidence.
- Misfire and rain multipliers are low confidence.
- Longbow lethality against mail is low confidence.
- Ammunition counts for rifle-musket and crossbow are unverified.
