# Close-Order Infantry Formations and Mechanics: Research Notes for the Battle Simulator

Scope: formation geometry, depth, speed, deformation, flank and rear vulnerability, compression, relief, anti-cavalry response, melee duration, and casualty rates, with a simulation-parameter section at the end. Figures are marked as **[sourced]** (traceable to a text), **[derived]** (arithmetic from sourced figures), or **[estimate]** (my judgment, to be calibrated). Where scholars disagree I say so.

Research caveat: web search in this session was limited. I confirmed the existence and gist of the Sabin, Krentz/Hanson, and Dupuy debates from secondary summaries, not from the primary texts. Treat the numerical values below as starting points, not authority.

---

## 1. Greek hoplite phalanx

**Frontage and spacing.** The hoplite shield (aspis) was roughly 0.9 m across. Orthodox reconstructions give about 0.9–1.0 m frontage per man in close order and 45–60 cm between files in the packed "othismos" model [sourced in summaries of the orthodox view; the 45–60 cm figure is cited in secondary discussion]. Krentz and others argue for looser order and a lighter panoply, which would widen frontage toward 1.0–1.2 m [estimate, based on the Krentz critique].

**Depth.** The standard depth is eight ranks (Thucydides and Herodotus describe eight-deep lines as normal; Plataea's Spartans and Athenians are usually cited at about eight). Epaminondas' left wing at Leuctra (371 BC) is reported at 50 deep, per Plutarch and Xenophon's tradition, and is a deliberate concentration on one wing, not the normal line [sourced to ancient authors, reliability moderate]. The Theban depth figure should be read as a striking exception.

**Ranks that fight.** Only the front two ranks, and at most three, could bring weapons to bear in the orthodox model. The rear ranks pushed and, per Hanson, added momentum and replaced fallen men. Krentz denies that rear-rank pushing was decisive [sourced debate].

**Speed.** Approach at walking pace (roughly 1 m/s) for orderly maintenance, with a final run of perhaps 100–200 m. Herodotus describes a run at Marathon; the distance and its reliability are contested [estimate, about 1.5–2.5 m/s in the final run].

**Formation change.** Turning and wheeling were slow and error-prone. Xenophon's Anabasis describes tedious countermarches, so a full reorientation of a hoplite file is measured in minutes [estimate: 2–5 min for a battalion-scale change].

**Rough ground and advance.** Hoplite lines lost alignment on slopes and in watercourses; the left-shield side drifted rightward toward the unshielded flank, a tendency both ancient and modern writers note. Expect the line to bow toward its right and lengthen gaps on the right [estimate, consistent with the common "drift right" description].

**Flank and rear vulnerability.** Very high. The right side of each hoplite was shielded by the neighbour on the right; the exposed flank was the file's rightmost man, and the rear was unprotected. Once a flank broke, the file collapsed by rolling up its neighbours [sourced, orthodox position].

**Compression.** The othismos doctrine (Hanson) describes pushing with shields and shoulders; Krentz and Van Wees dispute its scale. At the density implied by eight-deep close order, men cannot easily raise their spears. This is central to the simulation's compression penalty (section 6).

**Anti-cavalry.** Hoplites had weak protection from cavalry: spear fights against horses were possible but the formation was not built to form a pike-style hedge. Cavalry threats were met by staying tight and by light troops.

**Rotation.** Herodotus' account of Thermopylae describes Spartans fighting in ranks and the Persian pressure being broken up by Spartan discipline; the claim that the Spartans rotated fresh troops from the rear is attributed to later sources and remains debated [uncertain]. Do not hard-code Thermopylae rotation without a source.

---

## 2. Spartan training and cohesion

Sources (Xenophon, Plutarch's *Lycurgus*) describe the agoge: constant drill, rhythmic marching to the aulos, and collective exercise. The modelling implication is high cohesion and drill-speed formation changes, not superior weapons. Treat Spartans as a cohesion and morale bonus (e.g., +0.1–0.2 on recovery) rather than a frontage or fire change [estimate].

---

## 3. Macedonian sarissa phalanx

**Pike length.** Polybius (XVIII) and Asclepiodotus describe sarissae of about 14–16 cubits (roughly 6–7 m) in the Hellenistic period; earlier and some reconstructions suggest 5–6 m [sourced, length range contested by archaeology]. Use 5.5–6.5 m as the default.

**Syntagma.** The standard block was 16 × 16 = 256 men [sourced, Arrian's Tactica and Asclepiodotus]. Spacing was tight: roughly 1 m frontage per man.

**Ranks projecting.** Pike points from the first five ranks extend beyond the front, per Polybius' description of the "five-rank" projection [sourced]. Only the first five ranks point forward; ranks 6–16 hold the pike upright or over the shoulder to add weight and to prevent collapse.

**Fighting ranks.** 5 effective (points), with the others providing push and cover. Effective contact density is therefore high in the front, low at the rear.

**Speed.** Walking pace 0.9–1.1 m/s; the block loses cohesion above a fast trot, and cannot maintain the pike hedge at the charge. Change of direction requires a deliberate wheel or countermarch [estimate, 3–5 min for a syntagma-scale change].

**Rough ground.** Very poor. Pike hedges lose alignment on uneven ground, and gaps between pikes open quickly. Pike blocks are the formation most damaged by terrain [estimate].

**Flank and rear.** Highly vulnerable to flank attack and to any gap in the hedge. A single breach invalidates the points of the rear half of the block.

**Anti-cavalry.** The sarissa hedge was strong against cavalry frontal charges: horses refused to impale themselves, and the five projecting ranks cover the front. Cavalry attacking the flank or rear was the main threat [sourced in Polybius' comparison with Roman tactics].

**Compression.** Dense packing makes the front pikes effective but leaves the rear ranks ineffective. Pressure is transmitted down the shaft, so rear-rank pushing helps the front [estimate].

---

## 4. Roman manipular and cohort formations

**Triplex acies.** Three lines (hastati, principes, triarii), each of 10 maniples of 120 (hastati, principes) or 60 (triarii) [sourced, Polybius XVIII]. Maniples were arranged in a chequerboard, with intervals (gaps) in front of the next line. Relief: the rear line advances through the intervals of the front line to replace it, the classic "line relief" [sourced, Polybius XVIII.31–32].

**Frontage and spacing.** Polybius gives about three feet (roughly 0.9 m) of frontage per legionary in close order, with the maniple intervals making the line wider in total. The user brief quotes ~1.8 m per man for open or combat order; I'd default to 0.9 m for close order and 1.8 m for extended order, with the maniple intervals adding space [sourced in part, estimate for the 1.8 m figure].

**Depth.** A 120-man maniple is commonly reconstructed as roughly 10–12 ranks deep and 10–12 men wide, giving a frontage of about 10–20 m depending on spacing [estimate; reconstructions disagree].

**Pila volleys.** Hastati threw pila at 15–20 m, then closed with the sword. Javelin effective range ~20–30 m; the pilum's penetration was the main effect [sourced in general]. Only the front rank of hastati/principes throws, so the fire fraction is about one-quarter of the maniple on the first volley [estimate].

**Cohort (Marian/Caesarian).** The legion became ten cohorts of 480 men each, with six centuries per cohort [sourced: standard model]. The cohort has a deeper, more unified front than the manipular line; relief was by later reserve cohorts rather than interval passage. Frontage: ~1 m per man in close order [estimate].

**Speed.** Marching in step about 1.2 m/s, closing to the charge over ~50 m at about 1.5–2 m/s [estimate].

**Formation change.** Changing from triplex acies to column was a deliberate act with a minute or more of delay, and the manipular system was designed to shift quickly between line and column [estimate].

**Rough ground.** Intervals and chequerboard gaps gave better resilience than a continuous pike line; formations were more forgiving of irregularity [sourced in Polybius' comparison].

**Flanks.** Legions protected flanks with auxilia and cavalry; a bare flank was fatal (Cannae's cavalry envelopment, Carrhae, etc.) [sourced].

**Rotation.** Line relief via intervals is the best-attested rotation mechanism in ancient warfare; it is the prototype for the simulator's relief rule [sourced, Polybius].

**Cannae.** Hannibal's centre bent back into a crescent, and the Roman centre was pushed into a dense, compressed mass; Roman front lines could not wield weapons effectively in the crush [sourced: Livy and Polybius; severity disputed]. Use this as the compression reference case.

---

## 5. Pike-and-shot, Swiss and landsknecht squares, tercios

**Swiss/landsknecht.** Battle blocks of pikemen (often 4,000–6,000 men), with halberdiers on the flanks. Pikes of 4.5–6 m; front ranks project 3–5 ranks [estimate]. Depth 10–16 ranks, frontage ~1.2–1.5 m per man because of the wider stance and pike handling. Speed in the charge 1–1.5 m/s. The block was slow to change, and very vulnerable to artillery and to cavalry on the flanks. Morat (1476): Swiss blocks broke Burgundian lines but lost cohesion in the pursuit [sourced in general].

**Tercio.** The Spanish tercio combined pikemen and musketeers. A typical tercio of ~3,000 men had about one-third pikes and two-thirds shot in the later period; earlier tercios had closer to even splits [uncertain; the ratio changed over time]. Pike blocks in the middle, shot at the corners, with depth around 10 ranks for pikes and 6–8 for shot [estimate].

**Fire effectiveness.** Musket fire: 1–3 volleys per minute; fire fraction of a shot block about 0.3–0.5 for engaged ranks [estimate].

**Pike vs cavalry.** Pike hedges repelled cavalry frontally (Pavia-era and later accounts); cavalry was effective against shot and flanks [sourced in general].

---

## 6. Napoleonic and American Civil War formations

**Line.** Two ranks, frontage ~0.65–0.8 m per man (shoulder-to-shoulder), firing from two ranks. Line fire rate 2–3 rounds/minute for musket; hit rate per shot is low (on the order of 1–2% at effective range in many reconstructions) [sourced in general, numbers vary]. Speed 0.6–0.7 m/s at the ordinary step (75 paces/min); the "pas de charge" roughly 1.2 m/s [estimate].

**Column.** One to three files (or wider, company/battalion columns), depth high, frontage low; fast to move (1.0–1.5 m/s), vulnerable to fire and to cavalry on the flanks [sourced in general].

**Square.** Four faces, typically 4–6 ranks deep; good against cavalry, poor for firepower, very vulnerable to artillery [sourced in general].

**Skirmish order.** Loose, 1–2 m between men (extended), fire fraction high, low cohesion. Used by light infantry and to screen [estimate].

**Formation change.** Line to column or square: 1–3 minutes with drill, longer under fire [estimate].

**ACW.** Regiments of 300–1,000 men (typically 300–500 effective) in two or three ranks, with frontage ~0.7–0.9 m per man. Fire rate 2–3 rounds/min for rifled muskets; engaged fire fraction ~0.2–0.5 [estimate]. Lines were prone to shaking under fire and to uncoordinated advances; the flanks were the main vulnerability [sourced in general].

---

## 7. The pulse model of melee

**Sabin.** Philip Sabin, "The Face of Roman Battle," *Journal of Roman Studies* 90 (2000), argues that Roman battles were a "natural stand-off" punctuated by periods of localized, short charges into contact [sourced; primary PDF at https://www.Gwern.net/doc/history/2000-sabin.pdf; ACOUP discussion at https://acoup.blog/2025/12/18/intermission-battle-pulses/]. The "pulse" is the short contact burst, after which one side or both withdraw to reconstitute.

**Duration.** Sabin takes the sources to describe Middle and Late Republican battles as lasting several hours, typically one to three; but actual close-contact time within those hours is short [sourced via ACOUP; I could not confirm Sabin's exact melee-minute figures].

**Implication for the simulator.** Model battles as alternating standoff (fire, manoeuvre, morale-building) and contact (push-and-collapse) phases. Contact phases should be short (minutes), with rapid casualty spikes; standoff phases should accumulate fatigue and casualty from missile fire. Do not model a battle as continuous melee.

**Hoplite and pike contact.** Orthodox hoplite contact was a "shove" lasting seconds to minutes, followed by a long push. The contact model should reflect a short initial impact, then a pressure contest.

---

## 8. Melee duration and casualty rates

**Duration of melee.** Individual melee bouts, measured in the sources, are generally minutes, not hours. The longer engagements described by ancient sources are sequences of pulses [estimate, consistent with Sabin].

**Casualties.** Dupuy's combat "verities" state that the winner's casualty rate is generally lower than the loser's, and that the losing side's casualties rise sharply in pursuit and rout. Dupuy expresses rates per day, not per hour [sourced: Dupuy Institute summary at https://dupuyinstitute.org/2016/06/17/trevor-n-dupuys-combat-attrition-verities/]. I could not verify the user's brief figure of "~5% winner, much higher loser" as an hourly melee rate; treat it as a daily or whole-battle figure, and flag it as unverified in the simulator [uncertain].

**Civil War intensity.** Dupuy's Civil War data sits above his WWI/WWII examples, and critics (including Lawrence at the Dupuy Institute and Livermore) dispute the magnitude [sourced: https://johnhorncivilwarauthor.blogspot.com/2016/02/livermore-v-dupuy-analyzing-relative.html].

**Rout.** Casualty spikes come in pursuit, not in melee. Model rout separately with a pursuit casualty multiplier (see section 9).

---

## 9. Depth, pushing, crowding

**Morale.** Depth reassures the rear ranks and reduces panic; it counts as a morale input.

**Pushing.** Depth converts into effective pressure only when ranks can apply force. Beyond a threshold, rear ranks push but cannot fight.

**Replacement.** In the simulator, casualties in front ranks are replaced by rear ranks at a rate set by depth and cohesion. Pike and hoplite blocks replace front casualties quickly; manipular lines do so via relief.

**Crowding.** Men in dense blocks cannot raise weapons. Above a density threshold, fire and melee effectiveness fall. This is the compression penalty.

---

## 10. Simulation parameters

All values are starting estimates unless sourced. "Change time" is for a battalion-scale unit. Cavalry defence is the multiplier applied to cavalry attack effect against the formation (1.0 = no protection).

| Formation | Frontage/man (m) | File spacing (m) | Depth (ranks) | Fighting ranks | Fire fraction | Melee multiplier | Cav defence | Speed (m/s, formation) | Change time (s) | Flank vulnerability |
|---|---|---|---|---|---|---|---|---|---|---|
| Hoplite phalanx (orthodox) | 0.9–1.0 | 0.9–1.0 | 8 (range 4–12) | 2–3 | 0 | 1.0 | 0.9 | 1.0 walk, 1.5–2.5 run | 120–300 | Very high |
| Theban deep (Leuctra) | 1.0 | 1.0 | 50 (on one wing) | 2–3 | 0 | 1.0 (push ×1.3) | 0.9 | 1.0 | 300+ | High (one-sided) |
| Macedonian syntagma | 1.0 | 1.0 | 16 | 5 (pike points) | 0 | 1.2 front, 0.5 rear | 0.6 frontal, 1.5 flank | 0.9–1.1 | 180–300 | Very high |
| Roman maniple (manipular) | 0.9 close, 1.8 open | 1.0–1.8 (+ intervals) | 10–12 | 2 (one rank throws) | 0.25 first volley | 1.0 | 1.0 | 1.2 | 60–120 | Medium (chequer gaps) |
| Roman cohort | 1.0 | 1.0 | 6–8 | 2–3 | 0.2 | 1.0 | 1.0 | 1.2 | 90–180 | Medium |
| Swiss/landsknecht pike block | 1.2–1.5 | 1.2–1.5 | 10–16 | 4–5 (pikes) | 0 | 1.1 | 0.6 frontal | 1.0–1.5 | 300–600 | Very high |
| Tercio (pike/shot) | 1.0 pike, 0.7 shot | 1.0–1.5 | 10 (pike), 6–8 (shot) | 3–4 (pike), 2 (shot) | 0.3–0.5 | 1.0 | 0.6 pike, 1.0 shot | 0.8–1.0 | 300–600 | High |
| Napoleonic line | 0.65–0.8 | 1.0–1.5 | 2 | 2 | 0.5–0.7 | 0.8 | 0.9 | 0.65 (75 pace/min) | 60–180 | High |
| Napoleonic column | 1.0–1.5 | 1.5–2.0 | 4–20 | 0–1 | 0 | 0.6 | 0.5 | 1.0–1.5 | 60–120 | Very high |
| Napoleonic square | 1.0 | 1.0 | 4–6 | 1–2 | 0.4 | 0.7 | 1.5 | 0.4 | 90–180 | Low (all-round, artillery weak) |
| Skirmish order | 1.5–2.0 | 2.0+ | 1–2 | 1 | 0.6 | 0.4 | 0.5 | 1.0 | 30 | Low (no line) |
| ACW line (regiment) | 0.7–0.9 | 1.0 | 2–3 | 2 | 0.2–0.5 | 0.9 | 0.9 | 0.7 | 60–120 | High |

Notes on table values: "Melee multiplier" scales casualty infliction in contact versus a baseline line. Values under 1.0 for loose formations and column reflect reduced contact ability. These numbers are my estimates, not measurements.

### Formulas

**Push / pressure contest.** For two engaged formations A and B:

- Effective push: P = k_push · D_eff · C · M, where D_eff = min(fighting ranks + 0.5·push ranks, depth), C = cohesion (0–1), M = morale factor (0.5–1.2).
- Net pressure per tick: ΔP = P_A − P_B. If |ΔP| exceeds a yield threshold, the weaker side loses ground at v_yield = k_yield · |ΔP| / (frontage_A + frontage_B).
- Suggested k_push = 0.02 per rank-metre (estimate).

**Compression penalty.** With density ρ = men / (frontage · depth) in men per m²:

- Weapon effectiveness e(ρ) = 1 for ρ ≤ ρ_crit; e(ρ) = max(0.1, 1 − (ρ − ρ_crit)/(ρ_jam − ρ_crit)) for ρ > ρ_crit.
- Hoplite starting values: ρ_crit ≈ 2.5, ρ_jam ≈ 5 men/m² [estimate; calibrate against Cannae crush references].
- Apply e to melee and fire damage; the rear ranks get e = 0 when depth exceeds the reach of their weapon.

**Line relief.** A fresh unit replaces a fatigued front unit when fatigue F > F_relief (estimate 0.7):

- Swap time: t_swap = t_base + k_swap · √(frontage_men). Roman interval passage: t_base = 10 s, k_swap = 2 s (estimate).
- During swap, the front-line frontage has effective fire and melee multiplier 0.3.
- Relief fails if the interval is closed or the rear unit is engaged.

**Pursuit multiplier.** Casualties on a routing side: pursuit multiplier 2–4× the melee rate, with cavalry pursuit higher than infantry (sourced in general; calibrate to Dupuy's verities).

**Flank exposure.** Flank casualties ×2 (hoplite, pike) to ×3 (pike with no rear protection) compared with frontal contact; cavalry flank charge bonus ×1.5 over frontal.

### Source list

- Philip Sabin, "The Face of Roman Battle," *Journal of Roman Studies* 90 (2000), 1–17. PDF copy: https://www.Gwern.net/doc/history/2000-sabin.pdf. Discussion: https://acoup.blog/2025/12/18/intermission-battle-pulses/
- Victor Davis Hanson, *The Western Way of War* (1989); Hanson (ed.), *Hoplites: The Classical Greek Battle Experience* (1991). Krentz's chapter in *Men of Bronze* is discussed at https://acoup.blog/2025/11/14/collections-hoplite-wars-part-i-the-othismos-over-othismos/ and https://acoup.blog/2025/12/05/collections-hoplite-wars-part-iiia-an-archaic-phalanx/
- Peter Krentz, "Fighting by the Rules: The Invention of the Hoplite Battle" and related hoplite papers (primary URLs not verified this session).
- Polybius, *Histories* Book XVIII (pike, maniple, triplex acies). Arrian, *Tactica*; Asclepiodotus, *Tactica* (syntagma, pike). Herodotus; Thucydides; Xenophon, *Anabasis*; Plutarch, *Lycurgus* and *Pelopidas* (Leuctra depth).
- Livy, *History of Rome* (Cannae). Primary text is standard; URLs not verified.
- T. N. Dupuy, *Understanding War* (1987), *Numbers, Predictions and War* (1979); Dupuy verities summary: https://dupuyinstitute.org/2016/06/17/trevor-n-dupuys-combat-attrition-verities/ . Civil War critique: https://johnhorncivilwarauthor.blogspot.com/2016/02/livermore-v-dupuy-analyzing-relative.html
- Hastings shield wall, tercio ratios, Napoleonic fire rates, ACW frontage: standard secondary histories; I did not verify specific URLs this session. Treat those values as estimates needing a primary check.

### Key uncertainties (flagged)

1. Hoplite file depth and whether rear ranks pushed: unresolved (Hanson vs Krentz).
2. Thermopylae rotation: attested in later sources, not clearly in Herodotus. Do not hard-code.
3. Sarissa length: 5–7 m range; archaeology and text conflict.
4. Sabin's melee-minute figures: not confirmed; ACOUP suggests 1–3 hour battles but short contact.
5. Hourly casualty rates: no verified hourly source; Dupuy is daily. The brief's "~5% winner" figure is unverified.
6. Tercio pike/shot ratio: changes over time; use era-specific values.
7. Napoleonic and ACW hit rates and fire rates: highly variable in secondary sources.
8. All speed, change-time, and compression thresholds in section 10 are estimates. Calibrate against any available battle data before trusting outputs.
