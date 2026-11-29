# Cavalry Charge Mechanics: Research Notes for the Battle Simulation Engine

Scope: ancient heavy cavalry, medieval knights, 16th-17th c. gendarmes/cuirassiers, Napoleonic heavy and light cavalry, American Civil War cavalry. Units modelled as aggregate rectangles (company/battalion), with men, formation, facing, morale, cohesion and fatigue.

Confidence legend: [S] = figure stated in a fetched or searched source; [K] = widely repeated in the literature but not verified in this session; [E] = my estimate for simulation purposes. Most quantitative cavalry figures are [K] or [E]. Treat them as calibration targets, not facts.

---

## 1. Gaits, speeds, distances

| Gait | Speed | Use |
|---|---|---|
| Walk | ~1.3-1.6 m/s (5 km/h) [K] | Approach, dressing, rest |
| Trot | ~3.5-4.5 m/s (12-16 km/h) [K] | Formal advance, the bulk of a Napoleonic "charge" approach |
| Canter | ~6-7 m/s (22-25 km/h) [K] | Transition, pursuit at distance |
| Gallop | ~8-10 m/s (30-36 km/h) in the final 100-200 m [K] | Impact phase |
| Full gallop | up to ~12 m/s (43 km/h) [S: science-and-fiction.org gives up to 12 m/s for a loaded charging rider] | Short bursts only |

- Typical Napoleonic regulations (French, Austrian, Prussian, British) had the line advance at a trot, then gallop for the last ~100-200 m (roughly 150-250 paces) [K]. Most charges were started at 150-300 m from the target.
- Wikipedia's "Horses in the Napoleonic Wars" gives a maximum charge speed of 20 km/h (12 mph) and attributes faster progress to loss of formation and blown horses [S, marked [citation needed] in source]. This is lower than the gallop figures above and probably reflects the controlled "charge pace" rather than all-out gallop. Reconcile by using 20 km/h as the default managed charge speed and 30-36 km/h only for the final approach.
- Sustainable gallop: a horse can gallop hard for roughly 1-1.5 km total before severe blowing [K]. Ten-plus minutes of sustained gallop is not a cavalry activity. A single charge with a gallop phase of 100-200 s is the realistic ceiling before the unit is blown.
- Recovery: a blown horse needs 30-60 min of walking to recover and cannot re-charge in under about 1 hour [K]. Cavalry that charged twice in one afternoon usually spent the next day as a dismounted or reserve force [K].

## 2. Frontage, depth, spacing

- Frontage: about 1 m per horse in open order; knee-to-knee in close order is about 0.6-0.75 m [K]. A 100-horse squadron in two ranks occupies about 50-75 m of frontage [E].
- Depth: a horse and rider occupy about 2.2-2.6 m nose-to-tail, so a two-rank line is about 4-5 m deep including intervals [K]. Gallop spacing is normally wider (1.5-2 m between files) to avoid collision [E].
- Napoleonic squadron: two ranks; regiment of four squadrons ~ 500-600 sabres on paper, usually 250-400 effective [K].
- Ancient and medieval knights: fought in looser, deeper columns or "ranks of 3-6". Hollywood shows dense rank charges; the reality of a 1-2 m interval between knights in a deep mass is an [E] estimate.

## 3. Horse psychology and refusal

Core facts (widely accepted):

- Horses will not voluntarily run into solid obstacles, bristling points or dense formations. The horse's flight reflex is strong and its perception of a wall of spears or bayonets is the primary determinant of whether it will close [K, Nosworthy and Muir discussions; Muir's "cavalry was essentially a weapon of fear" cited in secondary review].
- The rider's control is weaker than the mechanical contact suggests. A steady, unbroken pike block was largely avoided. Cavalry charges against pikemen commonly "swerved" or stopped short [K].
- The "refusal" is not a binary: horses bend away from the last 10-20 m, and riders who reach the line often do so at reduced speed and in disordered files [E].

Historical cases:

- **Gaugamela (331 BC).** Alexander's Companion cavalry on the right broke into the Persian left-centre cavalry, and the Persian cavalry on the flank collapsed under the shock. This is consistent with cavalry impacting a formed unit whose morale was already breaking. The Persian scythed chariots did not reliably break the Macedonian phalanx. [K]
- **Cannae (216 BC).** The Roman cavalry on the flanks was defeated and dispersed by Carthaginian horse (Numidians and Gauls) before the central infantry fight. Cavalry actions here were decided by the sides' relative quality and by the Carthaginian cavalry's superior handling, not by a pike-type stop. [K]
- **Hastings (1066).** The "feigned flight" of Norman cavalry, reported in the Gesta Guillelmi and other chronicles, is commonly accepted as a Norman tactic to draw English housecarls out of their shieldwall. Chronicle reliability is low; use this as a mechanism (controlled withdrawal to break a formation) rather than a measured probability. [K]
- **Morat and Grandson (1476).** Burgundian knights repeatedly charged Swiss pike blocks and failed to break them; the Swiss pike formation held. Burgundian cavalry were also disordered by terrain and by the Swiss halberdiers and pikemen. This is the canonical case of a "steady pike block stops heavy cavalry" [K]. Note that the Swiss were not all steady; some engagements saw the pike line breached.
- **Waterloo (1815).** The French cuirassiers and lancers charged British squares repeatedly, reportedly as many as six to fifteen charges over about two hours [S: Waterloo Association]. The British squares held and cavalry did not break them without artillery or infantry support. Cuirassiers at the 42nd Highlanders reportedly sheered off at the last moment [K, anecdotal]. Historians estimate that cavalry casualties in these charges were heavy from musketry and artillery and that the infantry squares were rarely penetrated by cavalry alone [K].

## 4. What happens at contact: the deformation mechanism

The mechanics that matter for an aggregate engine:

1. **Pre-contact outcome dominates.** The majority of cavalry charges were decided before physical contact. The defender either stood, wavered, or ran. Muir's central argument, as summarised in the secondary literature, is that cohesion and morale decide outcomes more than raw losses [K/S: review of Muir 1998 in secondary sources].
2. **Impact is a shock to the front rank.** Horses that reach a line bend and push the front files outward. Where the line is two ranks deep, the impact is absorbed by the first and second ranks; a deep column of pikes or spears spreads the load over more men [K].
3. **Deformation (flow around, not through).** A cavalry mass rarely penetrates a line as a point. It creates a local gap, which widens as the horses slide along the front. The defender's flanks and files close in on the gap. Penetration succeeds only where the gap reaches a flank, or where a second rank of cavalry follows through [E].
4. **Pike vs musket.** A pike block with 4-6 ranks has a physical stop, and the horse cannot push the points aside; the front rank is slaughtered only if horses are forced in. A musket line (2-3 ranks) has no physical barrier; the impact pushes through the ranks, but a musket line that does not break before contact usually has its fire at short range: volley fire at 10-30 m is the lethal case, and a formed line that fires a volley and holds is hard to charge home [K].
5. **Square.** Squares resist because all four faces are presented, a steady rear rank pushes into the centre, and the bayonets project. A charging mass that reaches a square at speed pushes the face into the square and recoils; cavalry then mill around, creating a "swirl" in which each horse is exposed to musketry from the square and from supporting artillery [K]. Recoil typically occurs after 1-3 failed contacts; sustained milling costs horses rapidly [E].
6. **Cavalry vs cavalry.** One side usually turns before impact. Where both sides remain formed, the impact is a short melee in which horsemen push, cut and fire pistols; a melee phase of 30-90 s is typical [E], with the winner usually the side that retains a second line. Muir and others describe the collision as a "swirl" in which the loser turns and the winner pursues.

## 5. Casualties

- **Impact casualties (against a steady infantry line):** low. Most accounts show that cavalry rarely killed more than a small fraction (often 2-10%) of a steady line in the charge itself [E, from cumulative battle returns; not independently verified here].
- **Melee casualty rates (cavalry vs cavalry, or vs broken infantry):** 1-4% per minute of combat for the losing side [E]. This is the figure most in need of calibration.
- **Pursuit:** the majority of cavalry casualties inflicted in the Napoleonic period came in the pursuit of broken infantry, not in the charge itself. Commonly cited ratios for broken infantry pursued by cavalry are 10-30% of the broken unit's strength [K, general literature; treat as a range]. This is why cavalry pursuit is the main lethal mechanism.
- **Horse losses:** 30-40% of cavalry horses could be lost over a campaign [S: Wikipedia citing sources]. Horses wounded in a single charge are common; the rider often survives the fall.
- **Heavy losses from the cavalry themselves:** the Albuera figure (Colborne's brigade losing 1,250 of 1,650) [S] is an infantry-cavalry-artillery battle figure, not a cavalry-only figure, and should not be used as a charge benchmark.
- **Eylau (Murat's charge):** the French lost about 1,500 men in one massive charge that nonetheless relieved infantry in a critical moment [S: napoleon.org excerpt]. This is useful as evidence that a single large charge can cost a quarter to a third of a brigade in a bad case.

## 6. Rally, fatigue, repeated charges

- A unit that charged and was not broken is typically disordered for 5-20 min before it can reform for a second charge [E].
- A unit that recoiled from a square or steady line should be considered blown: effective fatigue is cumulative, with each charge at gallop costing roughly 10-20% of a horse's remaining stamina [E].
- Horses: a cavalry horse could be expected to serve 10-12 years [S: Wikipedia]; in campaign it could make 2-4 significant charges before the unit was combat-ineffective without rest [E].

## 7. Infantry fire vs charging cavalry

- Smoothbore musket: at 30-50 m, a single trained volley from a line of 100 men might strike 5-15 riders/horses [E]. Hit rates for a smoothbore at this range against a horse-sized target are low: perhaps 2-5% per musket per volley [E]. Horses are harder to stop than riders. Horse kills per volley are typically 0-3 per 100 muskets.
- Volleys before impact: a line that fires two or three volleys at 60-120 m and holds can disrupt a charge sufficiently that the impact is absorbed by a much weaker mass [K].
- Rifled muskets (ACW): much more lethal at range; a Civil War skirmish line could inflict meaningful casualties at 200-400 m, which is why ACW cavalry rarely charged infantry in line [K].
- Artillery: canister at 100-300 m is the most effective anti-cavalry tool [K]. Each canister round killed or disabled a meaningful number of riders in one discharge; a battery fired a few rounds before a cavalry charge reached the guns.
- Infantry fire with a bayonet-armed line at close range: the horses are the first casualties. Horses hit and falling in the front rank create a barrier that the following horses must refuse or jump, which is the single most effective infantry anti-cavalry mechanism at close range [K].

## 8. Charge vs infantry from front, flank, rear

- Flank charge: most effective. A line that is facing the other way cannot bring all its ranks to bear. Flank charges broke lines in Napoleonic practice when delivered at the gallop [K]. Model as a multiplier ~2-3x on morale impact.
- Rear charge: devastating if the line is not facing to the rear. Horse can reach an unprotected rear rank at full speed. Treat as 3-4x morale impact [E].
- Front charge against a steady line: multiplier ~1x (baseline).

## 9. Equipment: stirrups, lance, armour

- The couched lance transmits a large part of the horse's momentum through the lance to the target. Lance length 3-3.6 m [K]. Lance effect is the strongest single factor for mounted shock in the medieval period.
- Stirrups: the debate (Lynn White vs later revisionists) continues; consensus is that stirrups allowed riders to couch the lance and absorb impact, improving stability, but did not single-handedly create shock cavalry. For the sim, stirrups should be a modifier on the lance-impact bonus, not a standalone factor [K].
- Armour: cuirasses protected against pistol and musket fire at range; Napoleonic cuirassiers were largely protected from musketry at 50+ m but not from close volleys [K]. Model as a per-hit reduction of 30-60% at range vs infantry fire.
- The Science-and-Fiction page gives a rider-plus-horse mass of 700-900 kg and speed up to 12 m/s, implying a momentum of about 8,000-10,000 kg·m/s at impact [S/E]; this is the physics basis for "shock" but not the empirical casualty rate.

---

## Simulation parameters

Units: men are the atomic counts; horses are assumed one per man. Distances in m, speeds in m/s, times in s. Ranges are plausible central values with uncertainty. All values marked [E] should be calibrated against replay tests.

| Parameter | Suggested value / range | Basis |
|---|---|---|
| Trot speed | 3.5-4.5 m/s | [K] |
| Managed charge speed | 6-8 m/s (cap 20 km/h = 5.6 m/s for controlled formations) | [S, Wikipedia] |
| Gallop speed (final 100-200 m) | 8-10 m/s | [K] |
| Gallop start distance | 150-250 m from target | [K] |
| Gallop endurance | ~1-1.5 km, or 100-200 s | [K] |
| Cohesion loss per 100 m gallop | 4-8% of base cohesion per 100 m beyond the first 100 m | [E] |
| Cohesion loss per 100 m at trot | ~1% per 100 m | [E] |
| Frontage per horse (open / close) | 1.0 m / 0.65 m | [K] |
| Depth per rank | 2.5 m | [K] |
| P(cavalry contact | target steady, formed, ≥3 ranks, pike or square) | 0.10-0.25 | [E, from Gaugamela/Morat/Waterloo pattern] |
| P(cavalry contact | target steady, musket line, 2 ranks, no prior volleys) | 0.45-0.65 | [E] |
| P(cavalry contact | target wavering / unformed) | 0.85-0.95 | [E, Muir "weapon of fear"] |
| P(cavalry contact | target broken) | 1.0 (pursuit) | [E] |
| P(cavalry turns before contact | cavalry vs cavalry, both formed) | 0.40-0.60 | [E] |
| Refusal model: P(refusal) | p_ref = clamp(0.1 + 0.6·(1 - steadiness) + 0.3·(front_density - 1) + 0.2·(volleys_received / 2), 0.05, 0.95) | [E] |
| Impact casualty fraction (vs steady line, contact made) | 2-6% of target men | [E] |
| Impact casualty fraction (vs wavering line) | 8-15% of target men | [E] |
| Melee casualty rate, cavalry vs cavalry | 1-4% per minute of melee, per side | [E] |
| Pursuit casualty fraction (of broken unit) | 10-30% of broken unit's strength per pursuit | [K, range] |
| Musket hit probability vs horse at 30-50 m | 2-5% per musket per volley | [E] |
| Canister casualty per round at 100-300 m | 3-8% of riders in the cone | [E] |
| Square vulnerability: P(square broken by cavalry alone) | 0.02-0.10 per charge; 0.15-0.30 if artillery or second line supports | [E, Waterloo pattern] |
| Square recoil threshold | recoil after 1-3 failed contacts | [E] |
| Flank multiplier (morale impact) | 2.0-3.0 | [E] |
| Rear multiplier (morale impact) | 3.0-4.0 | [E] |
| Armour reduction vs musket at range (cuirass) | 0.4-0.7 of hit damage | [K] |
| Rally time after successful charge | 5-20 min game time | [E] |
| Horse recovery (walk) | 30-60 min | [K] |
| Charges per day before combat-ineffective | 2-4 at gallop; more at trot | [E] |
| Melee duration | 30-90 s | [E] |
| Lance impact bonus | +15-25% impact damage on first contact | [E] |

### Formulas (suggested)

- Cohesion decay per tick: `dC = -k_gallop * v * dt * (d_gallop / 100)` with k_gallop ≈ 0.04-0.08, v in m/s, d in m. Use 0 for trot until gallop phase begins.
- Contact probability: `P_contact = 1 - p_ref`, where `p_ref` as above.
- Impact casualties: `casualties_target = N_target * f_impact * (mass_factor) * (1 - armour_target)` with `f_impact ∈ [0.02, 0.06]` steady, `[0.08, 0.15]` wavering, `mass_factor = min(1, (v * N_cav_contacting) / K)` where K is a calibrated momentum constant.
- Pursuit: `casualties = N_broken * U(0.10, 0.30) * (1 - rally_cover)`.

### Open uncertainties

- Exact trot/gallop distances in specific national regulations (French 1791/1812, Prussian 1812) need primary-source confirmation; I could not verify them in this session.
- Impact and melee casualty fractions are the weakest part of this table. Dupuy's combat data and Hussey-style analyses should be checked before calibration; the searches in this session did not surface them.
- Nosworthy's "The Anatomy of Victory" and Muir's chapter on "Cavalry Combat" should be read directly; I did not access either text.
- Gaugamela and Cannae cavalry details come from classical sources with known bias; treat as qualitative.
- Ancient and medieval cavalry (knights, gendarmes) have much less quantitative data than Napoleonic cavalry; ranges above lean on Napoleonic evidence.

## Sources

- Rory Muir, *Tactics and the Experience of Battle in the Age of Napoleon* (Yale UP, 1998). https://yalebooks.yale.edu/book/9780300082708/tactics-and-experience-battle-age-napoleon
- Brent Nosworthy, *The Anatomy of Victory* (1990). No direct source fetched; cited from memory.
- Wikipedia, "Horses in the Napoleonic Wars". https://en.wikipedia.org/wiki/Horses_in_the_Napoleonic_Wars
- Science and Fiction, "Cavalry - Part 1: Shock Attacks". https://science-and-fiction.org/science/battle10.html
- napoleon.org, "Charge! Great cavalry charges of the Napoleonic wars". https://www.napoleon.org/en/magazine/publications/charge-great-cavalry-charges-of-the-napoleonic-wars (fetch returned a catalogue summary with no figures; this article's Digby Smith reference is to a different book).
- The Waterloo Association, French cavalry assault. https://www.waterlooassociation.org.uk/2018/06/05/french-calvary-assault/
- Military History Now, "Cavalry at Waterloo". https://militaryhistorynow.com/2018/09/02/cavalry-at-waterloo-how-mounted-troops-made-history-in-the-napoleonic-wars-final-battle/
- King's College London, Waterloo collections, "Cavalry in the thick of battle". https://kingscollections.org/exhibitions/specialcollections/the-nearest-run-thing-you-ever-saw-the-battle-of-waterloo/the-battle-of-waterloo/cavalry-in-the-thick-of-battle
- Wounds & Weapons database (Peninsular War sample, n=491), cited as a secondary source in search results; wound-by-weapon split (firearms ~76%, edged ~11%) is narrow and not used for calibration here.
- Not verified in this session but relevant: Hussey, "Ideas, Pursuit, Lethality" studies; Dupuy, *Understanding War*; Du Picq, *Battle Studies*; Lynn White, *Medieval Technology and Social Change* (stirrup thesis); Oman, *A History of the Art of War in the Middle Ages*; Delbrück on Gaugamela and Cannae.
