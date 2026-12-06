# Melee Combat and Armor: Quantitative Research Notes

Purpose: inputs for the aggregate melee resolver in the Rust battle simulator (units in contact, per tick).
Scope: ancient through Napoleonic / American Civil War (bayonet).

Confidence legend: **[S]** = sourced from a fetched or searched source in this pass; **[K]** = from background knowledge, not verified in this pass; **[D]** = derived estimate by this author, intended as a tunable default. Treat every [K] and [D] number as a hypothesis to calibrate.

---

## 1. Casualty dynamics in melee

### 1.1 Duration and pulses
- Sabin's position (*The Face of Roman Battle*, Journal of Roman Studies 90, 2000; see also *Lost Battles*, 2007) is that Middle/Late Republic Roman battles lasted "several hours (typically one to three)" [S, via acoup.blog summary], and that sustained close contact cannot continue for long, roughly "thirty-or-so minutes" [S, same summary]. The acoup critique notes this is asserted, not demonstrated, and that low-casualty contact "might stretch on for many minutes even to an hour or more" [S].
- The model is a **pulse**: periods of standoff or missile exchange punctuated by bursts of contact, with withdrawal and re-engagement. Keegan (*The Face of Battle*, 1976) is the origin of the experiential framing; Sabin's contribution is the quantitative pulse argument [S].
- Sustained continuous melee of an hour or more is best treated as an exception that needs fatigue or replacement to explain it. Use this as a design constraint: contact pulses of 5–30 min with rest or pullback between them.
- Appian's Forum Gallorum (43 BC) account has legionaries drawing apart "for a brief space" to breathe [S]; modern commentators treat it as embellished. Use as qualitative support only.

### 1.2 Battle durations (whole battle, not contact)
- **Hastings (14 Oct 1066):** sources describe a full day; one popular timeline says nearly ten hours [S, weak source]. Contemporary-style estimate ~8–9 h with pauses [K].
- **Towton (29 Mar 1461):** one contemporary account gives ten hours, fought in sleet and snow [S, National Archives]. Note the Battlefield Trust caveat that the fighting location rests on later reconstruction [S].
- **Cannae (216 BC):** envelopment battle of several hours [K].
- Whole-battle duration is dominated by lulls, pursuit, and maneuver; do not use it to calibrate contact intensity.

### 1.3 Casualty ratios and killed:wounded
- **Cannae:** Roman dead sourced in a range of roughly 50,000–70,000 across sources; Carthaginian losses roughly 5,700–8,000 [S, range from several encyclopedic sources]. Use the ratio ~8–10:1 as a dramatic outlier driven by the envelopment and pursuit, not by contact alone.
- **Pharsalus (48 BC):** Caesar's own account claims ~6,000 Pompeian dead and ~200 of his own; Plutarch gives ~15,000 Pompeian dead [K, not verified this pass]. The ratio is extreme for the same reason: the losing army broke and was cut down in flight.
- **Victor casualties:** Sabin's claim that victors rarely exceed ~5% fatalities, even in drawn-out engagements, is the key constraint [S, via acoup summary of Sabin]. Treat as a ceiling for the winning side's *dead*, not total wounded.
- **Dupuy (*Understanding War*, 1987; *Attrition*, 1990; Dupuy Institute site):** forces that win generally take lower combat loss rates than losers, attacking or defending; smaller forces have higher loss rates; surprise lowers the surprising side's losses [S, Dupuy Institute summaries]. The Dupuy exact melee ratios were not retrieved this pass [flagged gap].
- **Killed:wounded ratio:** In edged-weapon melee and pursuit, killed is a larger share than in missile battles. Working default: **killed ≈ 25–35% of total casualties** in melee-decided fights; **1:2 to 1:3 killed:wounded** [K/D]. In fire-dominated Civil War battles killed is closer to 1:3–1:5 [K]. This is uncertain by at least a factor of 2.

### 1.4 How many men actually fight
- Roman maniple: "typically 3 ranks of 40" is a reader claim cited in the acoup comments, not authoritative [S, weak]. Roman file width ~135 cm; conjectured hoplite file ~90 cm [S, acoup].
- Measure (sword/spear reach) about 1–2 m; contact outside measure "a few yards" (2–3 m) [S, acoup].
- Keegan and Goldsworthy-type claims: most of the front rank did no meaningful fighting; the proportion is qualitative [S, acoup citing Goldsworthy].
- Napoleonic: an infantry battalion was rarely in direct contact for long; only a small group engaged at a time, with constant irregular fire [S, weak secondary]. Nosworthy (*With Musket, Cannon and Sword*, 1996; ch. 11 on assault sequences) reportedly argues attacks often degenerated into inconclusive firefights [S, via review and wargame note; primary not read].
- **Working default:** effective engaged depth = **2 ranks** for pike and hoplite formations with a 3rd/4th rank contributing through pushing and replacement; **1–2 ranks** for shield-and-sword; **~1 rank** for line infantry with bayonets. The resolver should use "engaged men per meter of frontage" = 2–4 for melee lines, 0.5–1 for skirmish/loose.

### 1.5 Exhaustion and fatigue
- Armored fighting is energy-expensive. Askew et al. (*Proc. R. Soc. B*, 19 Jul 2011, doi:10.1098/rspb.2011.0816, Univ. of Leeds with Royal Armouries replicas) measured that wearing 15th-century plate (30–50 kg) cost "more than twice" the energy of unarmored activity, with shallow rapid breathing that "would likely limit" resistance [S]. No sample size or fight-specific endurance figures were reported [S].
- Boxing and marathon comparisons cited by acoup: longest boxing bout ~7 h; well-trained marathon runners ~2 h+ [S]. These are not combat analogues.
- **Derived exhaustion curve** (for a single unit in continuous contact, unrelieved):
  - Effective fighting output f(t) = f_min + (1 − f_min)·exp(−t/τ)
  - τ = 20 min for plate-armored men, 35 min for mail or lamellar, 45 min for light or unarmored [D]
  - f_min = 0.35 for plate, 0.5 for others, reached after ~60 min [D]
  - Recovery: full output returns after ~10–15 min out of contact (unit withdrawn to second line) [D]

---

## 2. Armor and shields

Weights [S unless noted]:

| Item | Mass (kg) | Notes |
|---|---|---|
| Lorica segmentata (Roman, plate) | 9–13.5 | Weight mostly on shoulders; popular sources, not measured museum data |
| Lorica hamata (Roman mail) | 11–15 | Sources disagree; a reenactor test gave 14.3 kg for 5 mm rings |
| Scutum (Roman shield) | 7–10 | One reenactor test gave 4.2 kg, likely a light replica |
| Late medieval plate harness (15th c.) | 30–50 (replica average 35 ± 5) | Leeds / Royal Armouries; a popular source gives 20–27 kg for a partial harness [low confidence] |

Protection effects [K/D; not verified this pass]:
- **Bronze panoply (archaic/classical hoplite):** strong against cut and against light thrown weapons at range; a spear thrust to the torso is largely stopped by the bronze cuirass; helmet is the critical vulnerability to cut and to the head.
- **Linothorax (layered linen):** comparable against cut, weaker against thrust and arrows at close range; much lighter (~5–8 kg [K]).
- **Mail:** very good against cut (blades rarely penetrate lightly), moderate against thrust (rings can be defeated by a point), poor against blunt impact (mace, hammer), and poor against bodkin arrows at close range.
- **Plate (15th c.):** near-immune to cut and to most arrows at normal ranges; vulnerable to thrust at joints, to pollaxe/hammer blunt trauma, and to close-range crossbow; main cost is fatigue, not penetration. Plate also makes men less effective in mud, as at Agincourt [S for mud and weight; K for mud effects].
- **Shields:** aspis (~7–8 kg, round, bronze-faced) and scutum (rectangular, ~7–10 kg) protect against missile and thrust; kite shield (mail-era, ~3–5 kg [K]) gives mostly arm protection with better mobility.

Missile resistance: arrows at normal range penetrate mail and gambeson unevenly; plate stops most longbow arrows beyond ~50 m [K]. Use a binary-ish "defeated / not defeated" roll rather than smooth damage reduction.

---

## 3. Weapon reach and formation

- **Sarissa:** ~5–6 m; sources range 5–7 m, Polybius' 16 cubits reduced in practice to ~14 cubits [S, weak sources]. Swiss pike ~5.5 m (18 ft) [S, Cambridge-affiliated article].
- **Hoplite spear:** ~2.1–2.4 m [K; not verified].
- **Sword:** ~0.6–0.9 m [K].
- **Push of pike:** five rows of pike projected in front of the front rank in the Macedonian phalanx [S]; Renaissance pike formations stacked ranks in depth [K]. Pike blocks fight by pressure and rank-depth, not by individual kills; kills come at the rear and flanks.
- **Shield wall (Hastings):** the English line held against Norman archery and cavalry for much of the day and broke when pursuit followed feigned retreats; the wall's strength was unity [S, English Heritage and History Hit summaries]. Line probably ~half a mile [S].

Resolver implication: reach advantage should act on the **first contact tick** only (who strikes before the other can). Sustained contact outcome depends on depth, morale, and fatigue, not raw reach.

---

## 4. Bayonet charge reality

- American Civil War: bayonet-caused wounds were under 1% of wounds treated, per the *Medical and Surgical History of the War of the Rebellion* as summarized [S, secondary]. Saber and bayonet wound count in that record: 922 [S].
- Napoleonic era: sources conflict. One gives sabre and bayonet wounds at 15–20% before 1850 and 4–6% after 1860 [S]; another cites Corvisier at 2.4% [S, secondary]. Treat the 2–5% range as the working value and the 15–20% figure as unverified.
- The bayonet charge usually did not reach contact. The threat decided the outcome: one side's nerve failed at distance [S, weak secondary; consistent with Nosworthy per reviews].
- Civil War example: the 20th Maine at Little Round Top, roughly 386 men, took 29 killed, 91 wounded, 5 missing (125 casualties, ~1/3 of the regiment) in a ~90-minute fight, with a charge at the end when ammunition ran low [S, SOFREP and Battlefields.org; charge origin contested, S].
- Jomini (shock still decisive) versus Clausewitz (firepower favors defense) [S, secondary]. Our data supports the Clausewitz side at the unit level for line infantry.

Working resolution for a charge against an intact, unbroken line (see parameters):
- P(defender breaks before contact) ≈ 0.75 if defender morale is high and fire has been delivered at ≥ 50 m; ≈ 0.90 if defender is already shaken.
- If contact occurs and defender is unbroken, P(defender breaks within one contact pulse) ≈ 0.4 [D].

---

## 5. Mounted versus dismounted knights

- Knightly charges against unbroken infantry (spear or lance) usually failed or stalled; the value was in breaking already-disordered formations [K].
- Dismounted men-at-arms fought as infantry at Agincourt and at Towton; their mail or plate and the field conditions (mud, sleet) are the main constraints [S for Agincourt and Towton conditions; K for mounted-charge failure pattern].
- Mounted charge against a stationary pike or spear line: high loss to horses; men are shaken but often survive. Model as high impulse, low kill.

---

## 6. Surrounded units and compression

- Cannae is the canonical case for envelopment and compression: the Roman center was pushed into a salient and packed; Livy and Polybius describe men unable to fight or move [K; not verified in this pass]. The acoup article uses Cannae as an example of crowd collapse under pressure [S].
- Compression deaths come from suffocation, trampling, and falling, not from individual wounds; they should be modeled as a density-dependent casualty term once frontage per man drops below ~0.5 m [D].
- A surrounded unit loses its ability to fight (morale collapse) faster than its casualty count implies; trigger rout when encirclement reaches ~60% of perimeter and the unit's nearest support is absent [D].

---

## 7. Simulation parameters

Units: casualties per minute of contact; frontage in meters; "engaged man" = a man within measure of an enemy.

### 7.1 Weapon melee factors (dimensionless, 1.0 = baseline sword)
| Weapon | Attack | Reach (m) | Armor penetration (vs. mail) | Armor penetration (vs. plate) | Source/confidence |
|---|---|---|---|---|---|
| Sword (gladius, spatha, short) | 1.0 | 0.7 | 0.6 | 0.1 | [D] |
| Spear (hoplite, ~2.3 m) | 1.1 | 2.3 | 0.9 | 0.2 | [K/D] |
| Sarissa / pike (5.5 m) | 0.6 per rank, 2–5 ranks | 5.5 | 0.7 | 0.15 | [K/D] |
| Mace / hammer / pollaxe | 1.3 | 0.9 | 0.2 (blunt) | 0.6 | [D] |
| Bayonet (musket, ~0.45 m) | 0.8 | 0.45 | 0.5 | n/a | [D] |
| Lance (cavalry, charge) | 2.0 (impulse) | 2.5 | 0.8 | 0.3 | [D] |

### 7.2 Armor values
Protection = fraction of hits neutralized (0–1). Weight kg per man. Fatigue multiplier = energy cost vs. unarmored (1.0 = none).

| Armor | Cut | Pierce (thrust) | Missile (arrow, close) | Bullet (ACW) | Weight kg | Fatigue ×  | Source/confidence |
|---|---|---|---|---|---|---|---|
| None | 0 | 0 | 0 | 0 | 0 | 1.00 | — |
| Gambeson / linen | 0.3 | 0.2 | 0.2 | 0 | 4 | 1.05 | [K/D] |
| Linothorax | 0.7 | 0.5 | 0.4 | 0 | 6 | 1.10 | [K/D] |
| Bronze cuirass + helmet | 0.8 | 0.6 | 0.6 | 0 | 12 | 1.25 | [K/D] |
| Lorica segmentata | 0.8 | 0.6 | 0.5 | 0 | 11 | 1.25 | [S weight, D protection] |
| Lorica hamata (mail) | 0.85 | 0.5 | 0.4 | 0 | 13 | 1.30 | [S weight, D protection] |
| Plate (15th c. harness) | 0.95 | 0.8 | 0.9 | 0.1 | 35 | 2.00 | [S weight and energy; D protection] |
| Aspis (shield) | +0.2 frontal | +0.2 | +0.4 missile frontal | 0 | 7.5 | +0.10 | [S weight; D] |
| Scutum (shield) | +0.2 | +0.2 | +0.5 missile frontal | 0 | 8.5 | +0.10 | [S weight; D] |
| Kite shield | +0.1 | +0.1 | +0.3 | 0 | 4 | +0.05 | [K/D] |

### 7.2a Blows against plate: Williams' energy rule (`plate_blow_k`, adopted)

The [D] plate row above (cut 0.95, pierce 0.8) and the weapon-vs-plate column of 7.1 are replaced, for hand blows
against a unit with `plate_mm`, by a measured energy rule:
- Energy to defeat flat mild-steel plate struck square on by an arrowhead: 55 J at 1 mm, 110 J at 1.5 mm, 175 J
  at 2 mm (Williams, "What can scientific analysis tell us about the effectiveness of medieval arms and armour",
  Wratislavia Antiqua, p. 172 [V], from Williams 2003, *The Knight and the Blast Furnace*). Power law through the
  three points: E(t) = 55 t^1.67 J (Wierzbicki's exponent, quoted there, is 1.6).
- Breastplates 1.5-3 mm, the maximum around 2 mm in the 15th century and rising to ~6 mm by the late 16th; limbs
  thinner (same page [V]). A 1415 harness: `plate_mm` [1.5, 2.0].
- Dating: `plate_mm` sits only on dated types (`english_man_at_arms_1415`, `french_man_at_arms_1415`,
  `french_knight_mounted_1415`, used by Agincourt). Full plate enclosing the body was complete by about 1420
  (Metropolitan Museum, "Fashion in European Armor, 1400-1500" [S]; Blair, *European Armour c. 1066-c. 1700*, 1958,
  ch. 3 [S, not seen]); Williams' thickness figures are for armour from the 15th century on (p. 172 [V]). Earlier
  14th-century men-at-arms wore mail with plate reinforcement and coats of plates, so the generic types carry no
  `plate_mm` and keep the protection table.
- A normal sword or axe blow delivers 60-130 J; a particularly strong man with a two-handed axe or sword a little
  over 200 J (Williams 2003 section 9.4, as reported by Devereaux, "Punching Through Some Armor Myths", A
  Collection of Unmitigated Pedantry, 2019 [S]; the 60-130 J range is attributed to the same section by several
  independent secondary reports; the book page itself not seen). Default `blow_j` [60, 130]; men-at-arms with
  pollaxes and two-handed weapons [60, 200].
- P(defeat) = P(E_blow > E(t)), blow energy and thickness uniform over their ranges.
- Upper bound on a blade's chance: the figures are for a point on mild steel, struck square on. An edge spreads the
  blow (Williams: edged weapons needed more than 130 J to defeat mail that arrows split at 80-120 J, via
  Devereaux), and good harness was medium-carbon steel (a 100 J arrow penetrated only 9 mm, Williams p. 172).
- Results: a 60-130 J blow defeats a [1.5, 2] mm harness 5% of the time; a 60-200 J blow 42%. The design table
  gave 0.19-0.26 (archers) and 0.51 (men-at-arms).
- Not covered: arrows (the same figures give ~0 against a breastplate, but the Gesta has arrows passing "through
  the sides and visors of the helmets", c. 13: gaps, not plate) and blunt trauma or knock-downs through
  undefeated plate (no measured rate found).
- Arrows against bronze (`arrow_energy_k`): the same law x 0.67 for bronze, on a rounded plate, with the arrow's
  energy at range and the share of the man the armour and shield cover. params/arrow_energy.md. Longbow and
  crossbow against plate are not yet given release energies (the old rule applies).

### 7.2b Harness weight: the repo's 30-34 kg against Williams' 15 kg

- Williams p. 172 [V]: 14th-15th century armour "seldom weighed more than 15 kg", 25 kg by the late 16th.
- Askew, Formenti and Minetti 2012 (Proc. R. Soc. B 279:640 [V]): "A suit of Medieval field armour (typically
  30-50 kg)" (no citation for the range). Their four replicas (English 1470-80, Milanese and Gothic, mid-late 15th c.)
  weighed 35 +- 5 kg including the arming doublet, 44% of body mass.
- Surviving originals: Metropolitan Museum, a field armour 20-25 kg with the helmet another 2-4 kg [S]; Blair,
  *European Armour* appendix, "Field armour, Italian, c. 1450: 57 lbs" = 25.9 kg (quoted by Fay on myArmoury [S]);
  Savage and Hall 26-32 kg for 15th-century Italian harness [S]; early-16th-century field armours 16.3 kg
  (Wallace Collection, Augsburg c. 1525) and 18.6 kg (St Louis, Nuremberg 1510-25) [S].
- Reconciliation: Williams' "seldom more than 15 kg" is below every surviving complete field harness weighed
  (16-26 kg, plus 2-4 kg helmet); the 30-50 kg is replica armour with its arming doublet, heavier than the originals.
  `load_kg` is armour plus kit: an original harness of 22-29 kg with helmet, plus arming doublet and mail
  gussets (~2-3 kg) and weapons (pollaxe or sword and dagger, ~3-4 kg), comes to ~27-36 kg. The repo's 30 (English),
  32 (French) and 34 (mounted) kg lie inside that range: `load_kg` is not changed.

Note: the bullet column is for ACW-era smoothbore and rifled muzzleloader; armor is effectively 0 for any period unless it is plate and the range is long. Calibrate to the simulation's era.

### 7.3 Casualty rate per minute per engaged frontage meter
Base rate for an even, fully-engaged contact pulse:
- **r_base = 0.0015 casualties per engaged man per minute** (≈ 0.15%/min) [D].
- Engaged men per frontage meter n_e = 2 (pike or hoplite), 1.5 (sword-shield), 1.0 (line infantry) [D].
- Casualty rate per frontage meter: **R = r_base × n_e × k_str × k_morale × k_armor × k_fatigue**

Modifiers:
- **k_str** (relative strength, local, >1 favors the stronger side): k_str = (S_self / S_enemy)^0.7 for the side whose casualties are computed, so the weaker side takes more losses. Use 0.7 exponent as default [D; Dupuy-consistent direction, not fit to data].
- **k_morale**: 1.0 at steady morale; 1.5 when the unit is shaken; 2.5 once morale is broken (rout: casualties jump, see pursuit rule) [D].
- **k_armor**: product of (1 − protection_vs_enemy_weapon) for the defender [D].
- **k_fatigue** = f(t)^−1 from Section 1.5, capped at 3.0 [D].
- **Winner/loser ratio**: losers receive ~2.5× the winner's rate in contact; ~6× during rout or pursuit [D].

Worked example (for sanity-check only): a 200 m frontage, two engaged ranks (n_e = 2), balanced strength, steady morale, no armor difference, 30-minute contact pulse: each side loses 0.0015 × 2 × 200 × 30 ≈ 18 men per side per pulse (≈ 9% of 400 engaged). Winner ≈ 0.4×, loser ≈ 1.0× of that per the 2.5 ratio. This is consistent with the "victors rarely exceed ~5% dead" constraint when the dead fraction is roughly 0.3–0.4 of total casualties. Adjust r_base if the calibration target is different.

### 7.4 Killed:wounded ratios
| Context | Killed share of casualties | Killed:wounded | Confidence |
|---|---|---|---|
| Ancient melee, decided by rout | 0.30–0.40 | 1:1.5 – 1:2.5 | [D/K] |
| Ancient melee, pulse contact | 0.20–0.30 | 1:3 – 1:4 | [D/K] |
| Medieval/early modern pike and plate | 0.15–0.25 | 1:4 – 1:6 | [K, low] |
| Napoleonic fire-dominated | 0.20–0.30 | 1:3 – 1:4 | [K] |
| ACW (fire-dominated, bayonets < 1% of wounds) | 0.25–0.35 | 1:2.5 – 1:3 | [S for bayonet share; K for ratio] |

Killed in rout and pursuit should use the higher end of each range.

### 7.5 Exhaustion curve
f(t) = f_min + (1 − f_min)·exp(−t/τ)

| Armor class | τ (min) | f_min | Time to f = 0.5 (min) |
|---|---|---|---|
| Unarmored / light | 45 | 0.50 | ~31 |
| Mail / lamellar / linothorax | 35 | 0.45 | ~24 |
| Plate | 20 | 0.35 | ~14 |

Recovery after pulling out of contact: linear to full output in 10–15 min [D].

### 7.5a Fatigue and the force of a blow (`blow_fatigue_k`, adopted)

The engine's melee power carried a design factor 1 - 0.6 x fatigue (up to 40% of a man's killing power lost when
spent). Measured data on striking force under fatigue show far less:
- Ten amateur boxers taken by a lower-limb circuit to RPE >= 18 (Borg 6-20) lost 4.26% of mean punch force (p
  0.027); strongest efforts -4.6%, weakest -9.8%; by punch -0.6% (jab) to -8.2% (left hook) (Bioengineering 12:1355,
  2025, "The Role of Lower Limb Kinetics in Boxing Punches and the Impact of Fatigue" [V]).
- Over amateur bouts, sparring and simulations, punch force and neuromuscular output do not deteriorate, although
  lactate rises steeply (Finlay et al. 2023, Eur J Sport Sci, systematic review with meta-analysis [S, abstract]);
  Hukkanen and Hakkinen 2017 found the force of a cross after three simulated rounds higher than before [S].
- Encoding: RPE >= 18 is the state the engine reads as an emptied W' (fast store spent, fatigue 0.85), so the
  blow factor is 1 - 0.05 x fatigue (0.0426 / 0.85). The slow (glycogen) and heat terms of `fatigue` share the
  coefficient for want of a measure of their own. That tired men deliver fewer blows is carried by the work:rest
  duty of the burst model (physio.rs) and the lulls (lull_fatigue), not by this factor.

### 7.6 Bayonet-charge resolution probabilities
| Situation | P(defender breaks before contact) | P(contact occurs and decides) |
|---|---|---|
| Defender intact, high morale, fire delivered at ≥ 50 m | 0.75 | 0.25 |
| Defender intact, low morale or already shaken | 0.90 | 0.10 |
| Defender shaken, charge from flank | 0.95 | 0.05 |
| Charging unit disordered | 0.60 (attacker breaks) | 0.40 |
| Contact, defender unbroken, first pulse | — | P(defender breaks) = 0.40 |
| Contact, defender breaks: casualty share at break | — | 0.05–0.10 of defender's engaged men lost in the flight |

These are calibration placeholders. None is measured. Replace with data when available.

---

## 8. Source list and gaps

Sourced in this pass:
- Sabin, P., "The Face of Roman Battle," *Journal of Roman Studies* 90 (2000) and *Lost Battles* (2007), via acoup.blog summaries: https://acoup.blog/2025/12/18/intermission-battle-pulses/ and https://scholars-stage.org/a-few-more-thoughts-on-the-terrors-of-pre-modern-battle/
- Keegan, J., *The Face of Battle* (1976), cited in the same sources.
- Askew, G.N., Formenti, F., Minetti, A.E. et al., "Energetic cost of armour," *Proc. R. Soc. B* (2011), doi:10.1098/rspb.2011.0816; ScienceDaily summary: https://www.sciencedaily.com/releases/2011/07/110719194352.htm
- Leeds / Royal Armouries Agincourt armour and mud summaries: https://www.leeds.ac.uk/news/article/2259/heavy-metal-hardens-battle
- Cannae casualty ranges: https://www.britannica.com/print/article/92664 ; https://www.history.co.uk/article/the-battle-of-cannae-one-of-the-most-pivotal-battles-in-western-history
- Hastings: https://www.english-heritage.org.uk/learn/1066-and-the-norman-conquest/what-happened-battle-hastings/ ; https://www.historyhit.com/how-the-battle-of-hastings-actually-unfolded/
- Towton: https://www.nationalarchives.gov.uk/agincourt/ (NA Towton PDF: https://cdn.nationalarchives.gov.uk/documents/towton.pdf) ; Battlefield Trust: https://battlefieldstrust.com/resource-centre/battlepageview.asp?PageId=794
- ACW bayonet share: https://www.civilwarmed.org/bayonet-wounds-in-the-civil-war/
- Napoleonic bayonet share (conflicting): secondary, Corvisier as cited in forum/blog sources; not reliable.
- 20th Maine: https://battlefields.org/learn/articles/defense-little-round-top ; https://sofrep.com/news/medal-of-honor-monday-joshua-chamberlain-was-running-out-of-ammunition-then-he-ordered-a-bayonet-chargeff/
- Roman armor weights: https://unrv.com/military/lorica-segmentata.php ; https://en.wikipedia.org/wiki/Lorica_hamata (secondary)
- Sarissa: https://en.wikipedia.org/wiki/Sarissa ; Cambridge Antichthon "length of the sarissa" (abstract only)
- Dupuy Institute: https://dupuyinstitute.org/tag/force-ratios/

Not verified in this pass (cite from background knowledge; confirm before use):
- Dupuy, T.N., *Understanding War* (1987), *Attrition* (1990): exact melee ratios.
- Nosworthy, B., *With Musket, Cannon and Sword* (1996), chapter 11.
- Hess, E.J., *Civil War Infantry Tactics* (2015): share of hand-to-hand combat.
- Goldsworthy, A., *The Complete Roman Army* (2003).
- Livy, Polybius on Cannae; Caesar, *Bellum Civile* 3.99; Plutarch, *Caesar* 46 on Pharsalus.
- Boardman, A., *The Battle of Towton* (1994): casualty estimate (English Heritage quotes "upwards of 28,000 deaths"; secondhand).
- Corvisier, A., on Napoleonic wound statistics.
- Hoplite spear length (~2.3 m) and Renaissance pike rank depth.

Principal gaps:
1. No verified per-minute melee casualty rate exists in the sources retrieved. All rates in Section 7 are derived defaults, not fits.
2. Napoleonic bayonet wound share conflicts between sources (2.4% vs. 15–20%). Treat as unresolved.
3. Towton and Pharsalus casualty numbers were not retrieved in verified form.
4. Armor protection values are author estimates. Only weights and the energy-cost finding have a source.
5. Dupuy's winner/loser ratios were summarized qualitatively; the 2.5× contact ratio is a design choice, not a measured value.

Recommended next steps for calibration: obtain Sabin 2000 full text for battle-by-battle figures; Dupuy's *Attrition* for loss-rate tables; Hess 2015 for ACW melee share; Nosworthy ch. 11 for assault sequences; Boardman 1994 for Towton.
