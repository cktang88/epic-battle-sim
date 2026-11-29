# Conduct Research: Cannae (2 August 216 BC, traditional Roman calendar)

Purpose: a per-contingent, per-phase conduct reference for reproducing Cannae in the battle simulator, with tolerance bands for validation. Companion to `docs/research/battles/cannae_hastings.md` (timeline overview). Where this file and that file disagree, this file records what the primary text supports and flags the change.

Confidence tags: [H] stated in a primary text read this session; [M] secondary or inference from a primary text; [L] contested or design estimate. "Design" marks a number chosen for the sim, not found in a source.

---

## 0. Source status and what was actually read

| Source | Read this session? | Notes |
|---|---|---|
| Polybius 3.107-118 (Thayer/LacusCurtius, `penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/3*.html`) | Yes, sections 113-117 via two fetches | Translation not identified; page is unproofread. Section numbers as the page gives them. |
| Livy 22.44-52 (Canon Roberts 1905, Wikisource `From_the_Founding_of_the_City/Book_22`) | Yes, sections 44-52 via one fetch | Fetched as a summary by the tool; quotes marked as such. Verify wording against the Latin before a hard assertion. |
| Sabin, "The Face of Roman Battle", *JRS* 90 (2000), pp. 1-14 (scanned PDF, `gwern.net/doc/history/2000-sabin.pdf`) | Yes, pp. 1-14 read as page images | This is not the Sabin chapter named in the brief. The chapter "The Mechanics of Battle in the Second Punic War", in Cornell, Rankov and Sabin (eds), *The Second Punic War: A Reappraisal*, BICS Suppl. 67 (1996), pp. 59-79, was NOT accessed. Its numerical content is therefore unverified here. |
| Daly, *Cannae: The Experience of Battle in the Second Punic War* (Routledge 2002) | No (publisher page and StrategyPage review only) | Chapter titles "Line infantry against line infantry" and "Encirclement" noted. Daly's depth and killing-rate figures are NOT used below. |
| Goldsworthy, *Cannae* (Cassell 2001) and *The Punic Wars* (2000) | No | Cited only as a secondary reference in the Sabin article. |
| Koon, *Infantry Combat in Livy's Battle Narratives* (BAR 2071, 2010) | No (paywalled; review snippet only) | Not used for any figure. |
| Lazenby, *Hannibal's War* (1978) | No | Not used for any figure. |
| Polybius 3.72 (Trebia), 6.19-26 (legion structure), 18.29-30 (frontage) | No | Cited via Sabin only. |

Attempts that failed: the Gutenberg Livy text returned HTTP 503; a Perseus Livy 22 path returned 404; the Livius.org Book 22 page returned 404. Wikisource and Thayer succeeded.

---

## 1. Sources: where they agree and where they conflict

| Quantity | Polybius 3 | Livy 22 | Other / modern | Sim band |
|---|---|---|---|---|
| Roman and allied foot | ~80,000 [H, 3.113] | 8 legions plus allies [M, 22.36, not re-read] | 50,000-60,000 on the ground favoured by some [M] | Use Polybius total ~80,000 with an engaged fraction (see Section 3) |
| Roman and allied horse | "rather more than 6,000" [H, 3.113] | not re-read | Split between Roman and allied horse not stated in the text read | ~6,000 total, half on each wing (design) |
| Carthaginian foot | ~40,000 incl. Celts [H, 3.114] | not re-read | — | ~40,000 |
| Carthaginian horse | 10,000 [H, 3.114] | not re-read | — | ~10,000 |
| Roman dead | ~70,000 "the rest... about seventy thousand" [H, 3.117] | 45,500 infantry + 2,700 cavalry killed [H, 22.49] | Modern bands 50,000-70,000 [M] | Killed 45,000-70,000 (see 6.2) |
| Roman captured | ~10,000 in the field [H, 3.117] | 3,000 infantry + 1,500 cavalry [H, 22.49]; a further ~4,500 are described in the summary text of 22.49-50 (not confirmed) | ~10,000 total "in the camp" tradition [M] | 5,000-12,000 |
| Roman escapees | ~3,000 to nearby towns [H, 3.117 via fetch] | not re-read | — | — |
| Carthaginian dead | 5,700 (4,000 Celts, 1,500 Iberians and Libyans, 200 horse) [H, 3.117] | ~8,000 [H, 22.52] | Sabin: 5,700 = 11% of Hannibal's force [M] | 5,500-8,000 |
| Varro's escape | 70 horse reached Venusia with Terentius [H, 3.117] | ~50 horse [H, 22.49] | — | 50-70 |
| Paullus | killed [H, 3.116-117] | killed; refused a horse; killed by missiles [H, 22.49] | — | killed |

Conflicts to flag:
- **Roman dead:** Polybius (70,000) and Livy (48,200 killed) differ by ~22,000. Livy's total does not include the captured. The sim checkpoint must be the band, not either number.
- **Carthaginian dead:** Polybius 5,700 vs Livy 8,000. The existing overview doc says CP-C5 "< 10%". Livy's 8,000 against ~50,000 is 16%. The check should be 8-16%, or use the Polybius-only check at < 12%.
- **Varro's escape:** 70 (Polybius) vs 50 (Livy). The existing doc uses 70 without attribution.
- **Roman cavalry split:** The existing doc gives 2,400 Roman plus 4,000 allied. That breakdown is not in the Polybius 3.113 text read this session. Mark as unverified.
- **Who deepened the maniples:** The Polybius 3.113 text read via the fetch summary ascribes the deepening to Terentius Varro. Another reading attributes it to the consuls collectively. Keep as [M]; do not hard-code who did it.
- **Dust/wind:** The existing overview says Polybius notes dust blowing in Roman faces. This was NOT confirmed in the Polybius sections read. Livy 22.43 is usually cited for a south-east wind (Volturnus) blowing dust into Roman faces [M, from memory, not re-read].

---

## 2. Order of battle (per contingent, with leader)

Clock times are absent from every ancient source. All times below are sim phases relative to first contact, or design estimates labelled as such.

### 2.1 Roman and allied army (consuls L. Aemilius Paullus and C. Terentius Varro)

Commanders at the start [M]:
- **Right wing, Roman horse on the river side:** L. Aemilius Paullus (Polybius 3.113 as read; consistent with Livy's account of Paullus taking the river side [M]).
- **Left wing, allied horse:** C. Terentius Varro (Polybius 3.113, per the fetch summary).
- **Centre, legions:** former consuls M. Atilius Regulus and Servilius Geminus (Polybius 3.113; Livy 22.45 [M]).
- The overall command of the line was shared; Varro is the one who deepened the maniples per the summarised Polybius reading [M].

| Contingent | Leader | Strength (design) | Equipment | Formation | Notes |
|---|---|---|---|---|---|
| Velites (light infantry, front of line) | none specific | ~1,500-3,000 (design; not in text) | Javelins, small shield, light helmet | Loose, in front of the maniples | Polybius describes light troops in front (3.113); they skirmish with the Balearics (3.114-115) [M] |
| Legion A (right-centre, consular) | Paullus-side legate | ~4,000-5,000 foot (design) | Scutum, gladius, pila, mail or bronze helmet | Maniples deepened: depth "several times" the frontage (Polybius 3.113 as read) | Hastati, principes, triarii in the usual three lines, but the deepening collapses the intervals |
| Legion B (left-centre, consular) | Varro-side legate | ~4,000-5,000 foot (design) | As Legion A | As Legion A | Same |
| Legion C and D (centre) | Atilius, Servilius (former consuls) | design | As above | As above | Pushed forward into the Gallic salient; this is where the compression happens (Section 4, phase 4) |
| Roman cavalry (right, by the Aufidus) | Aemilius-side prefect | design: ~2,400-3,000 (not in text) | Mail, lance, sword | Mounted line | Beaten first by Hasdrubal (Polybius 3.116); "broke" and fled |
| Allied cavalry (left) | Varro-side commander | design: ~3,000-3,600 | Mail, lance, sword | Mounted line | Broke, and Numidians pursued to the rear (Polybius 3.116 as read) |

Roman formation as a sim target:
- Maniples **deeper than they are wide** (Polybius 3.113: the depth of each maniple "several times greater than its front"; the Greek wording is comparative, not a rank count). Modern reconstructions propose 8-16 ranks in the centre [L]. The existing overview's "16 ranks" is not in the Polybius text read here and is treated as [L].
- Intervals between maniples **reduced**, so the legions stand closer than usual (Polybius 3.113). Sabin (JRS 2000, p. 7) treats this as the exceptional Cannae deployment: Romans normally used multiple lines and rotated, not single deep blocks.
- Frontage per man: Polybius 18.29-30 implies one legionary per six feet of front-rank frontage in close order; Vegetius 3.14 gives three feet. Sabin says the Cannae legions "fought in close order" and treats the Polybian figure as the better guide for normal combat [M, Sabin 2000 pp. 9-10]. Sim design: use ~1.0-1.5 m per man frontage in the deepened centre, ~1.8 m normally.

### 2.2 Carthaginian army (Hannibal Barca)

| Contingent | Leader | Strength (design) | Equipment | Formation | Notes |
|---|---|---|---|---|---|
| Balearic slingers and light infantry (front) | none specific | ~2,000-4,000 | Slings, javelins, light gear | Skirmish | Engage Roman velites first (Polybius 3.113-114) [M] |
| Gallic centre (Celts) | Hannibal and Mago (centre) | ~14,000-20,000 (design; Polybius's 4,000 Celt dead suggests a large share) | Long sword, shield, little armour | Convex salient, bulging toward the Romans | Designed to give ground; gives way under the legions' weight (Polybius 3.115) [H] |
| Iberian infantry (centre, beside Gauls) | Mago (centre) | ~8,000 (design) | Iberian sword (falcata), scutum-type shield | Alongside the Gauls | Lost ~1,500 with the Libyans (3.117) [H] |
| Libyan heavy infantry (left and right wings) | Hanno (right) and Hasdrubal's side (left) per Polybius reading [M] | ~8,000-10,000 (design) | Captured Roman gear (Polybius 3.113 note) and mail or shield | Deep wing blocks, held in reserve | Wheel inward to strike the Roman flanks (Section 4, phase 3) |
| Spanish and Gallic heavy cavalry (left) | Hasdrubal | ~4,000-5,000 (design) | Heavy lance, sword | Mounted | Beats the Roman right-wing horse, then turns on the rear of the legions (Polybius 3.116) [H] |
| Numidian light horse (right) | Hanno (right, per Polybius reading) | ~4,000 (design) | Javelins, no armour | Loose | Breaks the Roman left wing (Polybius 3.116); pursues the fugitives |
| Carthaginian cavalry in general | Hasdrubal (left), Hanno (right) [M] | 10,000 total [H, 3.114] | — | — | — |

Carthaginian formation as a sim target:
- Crescent (Polybius 3.113-114): Gauls and Iberians in a convex arc, Libyans on the wings as a reserve, cavalry on the wings beyond them [H].
- Hannibal's stated aim: keep the Libyans as a reserve for the battle (Polybius 3.114) [H].
- The crescent is designed to "give way" in good order (Polybius 3.115 as read: "borne down by the weight of the legions, they gave way and fell back") [H], not to route.

### 2.3 Troop condition (both sides)

- **Romans:** Recent defeats at Trebia and Trasimene, a large levy, many inexperienced soldiers; morale was a stated concern in the Roman camp (Livy 22.44 [M]). The Roman dust and sun problem (Livy 22.43 [M]). Condition: fresh, not fatigued at dawn, low-to-moderate experience. Design: experience 0.5 for legions, 0.3 for allied infantry.
- **Carthaginians:** A veteran core from Trebia and Trasimene, with a long campaign in Italy. Libyans and Iberians high experience (design 0.8). The Gauls are less reliable, partly from defections; motivation low-to-middling (design -0.1 to 0.2). Numidians and Spanish horse high experience.
- Neither side is recorded as tired at the start; the battle is a single morning-to-afternoon contest. Design: rest 0.7 (Carthaginian) and 0.7 (Roman) at start.

### 2.4 Leaders (personality as a sim input)

- **Hannibal** (centre): skill very high (0.95), initiative high (0.8), caution moderate (0.4), charisma high (0.9), obedience not applicable (he is the planner), courage high (0.9). Designed the crescent and the held reserve (Polybius 3.113-114) [H]. Leads from the centre; `leads_from_front` true is defensible but not stated in the text [M].
- **Hasdrubal** (left cavalry): skill high (0.85), aggression high (0.85), initiative high (0.8, acts on his own judgement when he sees the Roman rear is open), obedience moderate (0.6). Turns the cavalry from the wing to the Roman rear (Polybius 3.116) [H].
- **Hanno** (right, Numidian horse): skill moderate (0.6), aggression high (0.8), obedience moderate-high (0.7). Commands the Numidians who break the Roman left [M].
- **Mago** (centre, with Hannibal): skill moderate (0.6), courage moderate (0.7). Role in the centre is only attested by Polybius 3.113 [M].
- **Maharbal** (cavalry, later phase): Livy's remark at 22.51, "you know how to win a victory, Hannibal; you do not know how to use it" [H, Livy 22.51 as read]. Aggression very high (0.9), initiative high (0.8), caution low (0.2). His role in the battle itself is unclear and only attested in Livy's aftermath narrative [L].
- **Paullus** (Roman consul, right, killed): skill moderate (0.55), caution high (0.7), aggression low-moderate (0.4), courage high (0.9), `leads_from_front` true (he fights in the centre and is killed there; Livy 22.49 [H]). Livy's narrative has him wounded and then killed by missiles; Polybius records his death [H].
- **Varro** (Roman consul, left, escaped): skill low-moderate (0.4), aggression high (0.8), caution low (0.3), courage moderate (0.5), obedience moderate (0.6). Polybius and Livy both record his escape (Polybius: 70 horse; Livy: 50) [H]. Livy's account is hostile to Varro (Wikipedia summary, not verified here). Varro deepened the maniples (summarised Polybius reading) [M].
- **Atilius and Servilius** (former consuls, centre): skill moderate (0.55), courage high (0.8), `leads_from_front` true; both killed (Polybius 3.116 as read) [H].
- **Numidian prefects and Roman cavalry commanders:** unnamed in the text read; design as anonymous leaders with skill 0.5.

---

## 3. Phase-by-phase conduct

Phase boundaries are the sim's checkpoints. Durations are design estimates unless marked.

### Phase 0. Deployment and dust (design: about 60-90 min before contact)
- Romans advance from the camp and form the deepened centre and the cavalry at the river (Polybius 3.113).
- The Carthaginians are already in line (Polybius 3.113-114).
- Dust and sun favour the Carthaginians (Livy 22.43 [M]). Sim: a visibility and missile penalty for the Romans for the first 30-60 minutes.
- No clock time is given. Design start: 06:00 (scenario default), contact around 07:00-07:30.

### Phase 1. Skirmish (design: 15-30 minutes; not in any source)
- Balearic slingers and light infantry engage the Roman velites in front (Polybius 3.113-114) [H for the order, L for duration].
- Pila volleys: the sources do not give a volley count at Cannae. Zhmodikov (cited in Sabin 2000, p. 12) argues that pila were thrown more often than the "charge with swords" model allows, and cites Ilerda, where pila were "exhausted" after five hours of fighting (Caesar BC 1.45-6 via Sabin) [M]. Design: 1-2 volleys per front-rank man before close contact, not a sustained exchange. Sabin notes that front-rankers would have difficulty retaining javelins after launching them, so spent pila were likely picked up from the ranks behind (Sabin 2000 p. 12) [M].
- Velites retire through the intervals or to the flanks when hit. The Roman velites are the first losses, but they are a small share.

### Phase 2. Cavalry clash on the Roman right (design: first break 30-60 min; complete sequence 60+ min)
- Hasdrubal's Gallic and Spanish heavy horse meets the Roman horse by the river. The Roman horse breaks (Polybius 3.116) [H].
- Sabin (JRS 2000, p. 4) says the Gallic and Spanish cavalry needed "at least an hour, and probably a lot longer" to beat the Roman cavalry, wheel to the other wing to see off the allied horse, and then attack the infantry from the rear [M]. This is the key timing constraint for the cavalry phase, and it is longer than the 30-60 minute checkpoint in the overview doc.
- Numidians (Hanno's wing) break the Roman allied horse on the left and pursue (Polybius 3.116) [H].
- Hasdrubal then turns the cavalry onto the rear of the legions (Polybius 3.116: "charging the Roman legions in the rear") [H].

### Phase 3. Infantry contact and the Gallic give (design: 30-60 min after the cavalry break)
- Legionaries advance into the Gallic and Iberian salient. The salient "gave way and fell back" under the weight of the legions, bending into a concave shape (Polybius 3.115) [H].
- The retreat is not a rout: the Gauls stay in formation and hold a line (the text says the crescent is retreating; Polybius 3.115). Sabin (p. 6) identifies this as the key Cannae mechanic: the centre was transformed from convex to concave, drawing the legions into the trap [H, Sabin p. 6 citing Polybius 3.113-15].
- The Libyans on each wing wheel inward (Polybius 3.115 as read: "those on the left wing faced to the right, and, dressing by the left, charged their right flank") [H]. Livy 22.47 has the wings "extended and closed round them in the rear" [H, as summarised].

### Phase 4. Compression and envelopment (design: 60-120 min)
- The Roman centre, now pushed into the crescent, is attacked from front and both flanks. The legions "closed up from the wings toward the centre" (Polybius 3.115 as read) [H].
- Compression: the legions are pressed into a shrinking mass. Polybius: the circle "became more and more contracted" (3.116 as read) [H]. Sabin (p. 6, citing Polybius) and Livy 22.47 describe the Roman deep column as bearing down on the Gallic division with its own weight, so the front ranks cannot use their weapons freely [H].
- Sim consequence: the Roman centre's effective frontage shrinks as the mass compresses; rear ranks cannot fight. Sabin (p. 4) notes that under sustained crowding, casualties rise sharply and are mostly suffered by the victors only at the end.
- Consul Atilius and Servilius die in the centre (Polybius 3.116) [H].

### Phase 5. Mass killing and break-up (design: 2-4 hours, total)
- The surrounded army is destroyed in a sequence, not in one moment. The history.com synopsis says "over the next several hours" [M, secondary].
- Some Roman units break out and flee north toward Canusium/Venusia (Polybius 3.116-117 as read; Livy 22.50-51 [M]). About 3,000 escape to nearby towns (Polybius 3.117, via fetch) [H].
- Terentius Varro escapes with 50-70 horse (Section 1) [H].
- Paullus is killed in the centre (Polybius 3.116, Livy 22.49) [H].
- Numidian horse pursue the fugitives (Polybius 3.117) [H].
- Prisoners: ~10,000 taken in the field (Polybius 3.117) or ~4,500 (Livy 22.49-50, summary) [M].

### Phase 6. Aftermath (design: afternoon and the following day)
- Carthaginian pursuit and the taking of the Roman camp the following day [M, overview doc; not verified here].

---

## 4. Killing rate and casualties by phase

No source gives an hourly rate. The derived rates below are for the sim's calibration, not for citation.

| Phase | Roman killed (design share of ~70,000 total) | Carthaginian killed | Cause | Notes |
|---|---|---|---|---|
| 0-1 Deployment and skirmish | < 2% (velites) | < 1% (slingers, light troops) | Missile | Sabin: missile losses small in the first phase [M] |
| 2 Cavalry clash | Roman cavalry: most of the ~6,000 horse | Carthaginian cavalry: ~ a few hundred | Melee, pursuit | Most Roman horse escaped or died (Varro's 50-70 are the survivors) |
| 3 Gallic give and Libyan turn | Modest (a few thousand) | Gauls: most of the 4,000 Celt dead (Polybius) | Melee against the salient | The Gauls take the greater share of the Carthaginian dead, which fits a formation that gave ground under pressure [M] |
| 4 Compression | Large, the bulk of the dead | Small | Crowding, flank and rear attack | Sabin: victors rarely suffer more than ~5% fatalities even in drawn-out fights [M, Krentz via Sabin p. 5] |
| 5 Break-up and hunt | Remainder of the ~70,000, plus the captured | Small | Pursuit, Numidian horse | Prisoners taken in this phase |

Carthaginian dead by unit (Polybius 3.117): 4,000 Celts, 1,500 Iberians and Libyans, 200 horse. Livy's 8,000 is not broken down [H].

Sabin's comparison: the Carthaginian loss was about 11% of their force, "easily explicable" as the cost of annihilating a much larger Roman army (Sabin 2000, p. 5 note 25) [M].

Killing-rate implication (derived, design): killed Romans 45,000-70,000 over roughly 3-5 hours of the encirclement and break-up gives 9,000-23,000 deaths per hour in the sim's final phase. This is the rate the sim must produce in the encirclement, not the initial clash.

---

## 5. Per-phase checkpoints for the simulation

Grade A (must) items are the outcome. Grade B (should) items are phase timing. Tolerances are ranges.

| ID | Phase | Checkpoint | Tolerance | Grade | Source |
|---|---|---|---|---|---|
| CN-1 | 2 | Roman right-wing cavalry broken by Hasdrubal | First break 30-60 min after first contact | B | Design; overview CP-C1, revised |
| CN-2 | 2 | Hasdrubal's cavalry completes the sequence (beat horse, wheel, hit the legions' rear) | 60-120 min after first contact | B | Sabin 2000 p. 4 ("at least an hour, probably longer") |
| CN-3 | 3 | Gallic salient gives ground in order, no rout | Salient retreat without rout through the 1000-1100 window (design clock) | B | Polybius 3.115 |
| CN-4 | 3 | Libyan wings turn inward against the legions' flanks | Starts within 15 min after the salient gives ground | B | Polybius 3.115 |
| CN-5 | 4 | Roman centre compresses; effective frontage falls | Roman centre frontage drops by at least half by end of phase 4 | B | Polybius 3.116; Sabin p. 6 |
| CN-6 | 5 | Roman killed (incl. Paullus) | 45,000-70,000 killed | A | Livy 22.49; Polybius 3.117 |
| CN-7 | 5 | Roman killed plus captured as share of field army (~80,000 foot + ~6,000 horse) | 55-90% | A | Polybius 3.117; Livy 22.49 |
| CN-8 | 5 | Carthaginian killed | 5,500-8,000, i.e. 8-16% of ~50,000 | A | Polybius 3.117; Livy 22.52; Sabin p. 5 |
| CN-9 | 5 | Roman dead to Carthaginian dead ratio | 5-15 | A | Derived from CN-6 and CN-8 |
| CN-10 | 5 | Paullus killed | leader-death event fires for the Roman consul in the centre | A | Polybius 3.116; Livy 22.49 |
| CN-11 | 5 | Varro escapes with cavalry | Varro survives with 50-70 horse | B | Polybius 3.117; Livy 22.49 |
| CN-12 | 5 | Numidian horse pursue fugitives | Pursuit after the break; survivors reach Venusia-side | B | Polybius 3.117 |
| CN-13 | 4-5 | No Roman unit rallies as a body after the centre compresses | Rally events inside the encirclement are rare (fewer than 10% of the centre's men rejoin the fight) | C | Sabin 2000 pp. 4-6 (degree of collapse) |
| CN-14 | overall | Carthaginian centre is the last to break | Centre remains a contiguous line until phase 4 | C | Design |

---

## 6. Simulation parameters (mapped to `crates/sim/src/scenario.rs`)

Unit type ids from `crates/sim/data/ancient.json` and `common.json`: `roman_legionary`, `roman_triarius`, `velites`, `roman_cav`, `gallic_warrior`, `iberian_scutarius`, `libyan_heavy`, `carthaginian_heavy_cav`, `numidian_cav`, `balearic_slinger`. Formations from `common.json`: `manipular`, `deep_mass`, `open_order`, `skirmish`, `mounted_wedge`, `cav_line`, `cav_loose`, `line2`, `line3`.

Note: there is no separate `hastati` or `principes` unit type. Use `roman_legionary` with `formation: "manipular"`, `ranks` set to the depth (design 8-12 for the deepened centre, 6 for the wings), and `per_line` / `line_gap` for the three lines if the sim is to represent them.

### 6.1 Sides
- `side` Romans: `retreat_bearing` roughly 0-360 north-east toward Canusium (design 40-60 degrees; verify against the map). `army_break`: 0.45 default, but CN-6 and CN-7 imply the Romans never reach a rout threshold that stops the killing. Use 0.8 to keep the break from ending the battle before the encirclement finishes.
- `side` Carthaginians: `retreat_bearing` opposite, `army_break` 0.45.
- Doctrine: Romans `attack_style: "shock"`, `pursuit: "never"` for consuls, `pursuit: "free"` for Varro's horse. Carthaginians `attack_style: "shock"` for Hasdrubal's cavalry and `pursuit: "free"` for the Numidians.

### 6.2 Commands and leaders
`CommandSpec` tree (echelon: `army` root, `wing` for cavalry wings, `corps` for the centre, `brigade` for each legion):

| Command id | Name | Leader (LeaderSpec) | Key fields |
|---|---|---|---|
| `rom_army` | Roman and allied army | Paullus (shared with Varro) | — |
| `rom_right_cav` | Roman horse by the river | Paullus (leader) | skill 0.5, aggression 0.5, initiative 0.4, courage 0.8 |
| `rom_left_cav` | Allied horse | Varro | skill 0.4, aggression 0.8, caution 0.3, courage 0.5 |
| `rom_centre` | Legions (consuls Atilius, Servilius) | Atilius (or Servilius) | `leads_from_front: true`, courage 0.8, skill 0.55 |
| `rom_legion_a`, `rom_legion_b` | consular legions | legates (anonymous, skill 0.5) | `experience` 0.5, `motivation` 0.0, `rest` 0.7 |
| `rom_velites` | velites | none | `experience` 0.3 |
| `car_army` | Carthaginian army | Hannibal | skill 0.95, initiative 0.8, caution 0.4, charisma 0.9, courage 0.9 |
| `car_centre` | Gallic and Iberian centre | Mago | skill 0.6, courage 0.7 |
| `car_left_cav` | Spanish and Gallic heavy horse | Hasdrubal | skill 0.85, aggression 0.85, initiative 0.8, obedience 0.6 |
| `car_right_cav` | Numidian horse | Hanno | skill 0.6, aggression 0.8, obedience 0.7 |
| `car_libyans_l`, `car_libyans_r` | Libyan heavy infantry on each wing | Hanno (right); Hasdrubal's wing officer (left) [M] | `experience` 0.8, `motivation` 0.3, `rest` 0.8 |
| `car_slingers` | Balearic slingers | none | `experience` 0.6 |

### 6.3 Units (UnitGroupSpec)
Elements at `men` per element, count per group. Use the design counts in Section 2 scaled to the sim's element size.
- `roman_legionary`, formation `manipular`, `ranks` 8-12 (centre), 6 (wings), `per_line` and `line_gap` for hastati/principes/triarii if three lines are needed; `experience` 0.5; `motivation` 0.0 to 0.1; `rest` 0.7.
- `velites`, formation `open_order`, `experience` 0.3.
- `roman_cav`, `experience` 0.4.
- `gallic_warrior`, formation `deep_mass` or `open_order`, `experience` 0.5, `motivation` -0.1 to 0.2 (the Gauls were the least reliable part of the army), `morale` 0.6.
- `iberian_scutarius`, `experience` 0.8.
- `libyan_heavy`, `experience` 0.8, `motivation` 0.3, `rest` 0.8. Deployed as wing blocks; two groups, one per wing.
- `carthaginian_heavy_cav`, `experience` 0.8, `motivation` 0.6 (Hasdrubal's Spanish and Gallic horse).
- `numidian_cav`, `experience` 0.9, `motivation` 0.5.
- `balearic_slinger`, `experience` 0.6, `doctrine.fire_range` in the 100-150 m band (design).

### 6.4 Orders and script (ScriptEntry / OrderSpec / Condition)
- `car_left_cav` at t=0: `OrderKind::Attack` on the Roman right cavalry (`rom_right_cav`). Order with `pursue: true`.
- `car_left_cav` after `Routed { command: "rom_right_cav", frac: 0.5 }`: `OrderKind::Attack` with `target` = a position on the Roman rear (CN-2). Use `via` to route around the Roman centre. This is the Polybius 3.116 manoeuvre.
- `car_right_cav` after `Routed { command: "rom_left_cav", frac: 0.5 }`: `OrderKind::Attack` on the allied horse's retreat line, then `pursue: true`.
- `car_centre` at t=0: `OrderKind::Withdraw` triggered by `EnemyNear { command: "rom_centre", dist: 60 }`. This gives the controlled give (CN-3). Use `leader.discretionary` only if the centre's leader initiative is high.
- `car_libyans_l` and `car_libyans_r`: `OrderKind::Hold` until `Engaged { command: "car_centre" }` or `FatigueAbove` on the centre, then `OrderKind::Attack` with `deploy: "echelon"` toward the Roman flanks (CN-4).
- `rom_centre` at t=0: `OrderKind::Attack` with `deploy: "lines"`, `lines: 3`, `line_gap` small to represent the deepened maniples.
- Roman consul leaders: `LeaderLost` for Paullus fires in the centre (CN-10).

### 6.5 Zones and terrain
- Aufidus (river): on the Roman right; `terrain: "river"` along the Roman right flank. The river prevents the flanking of the Roman cavalry at the start.
- Open plain otherwise: `terrain: "open"`. No high ground; no terrain bonus.
- Weather: `weather.wind_bearing` toward the Carthaginians' side (design: 180 degrees, i.e. from the south-east to the north-west; verify), `wind_speed` 5-8 m/s (design), applied as a visibility and missile penalty for the Romans in phase 0.

### 6.6 Checkpoints (Checkpoint / CheckTest)
Translate Section 5 directly:
- `Losses { side: "romans", min: 0.55, max: 0.90 }` (CN-7).
- `Losses { side: "carthage", min: 0.08, max: 0.16 }` (CN-8).
- `LossRatio { a: "romans", b: "carthage", min: 5.0, max: 15.0 }` (CN-9).
- `LeaderKilled { command: "rom_army", ... }` for Paullus (CN-10); `LeaderKilled` for Atilius and Servilius (B).
- `Contact { command: "car_left_cav", from: "0:30", to: "1:30" }` (CN-1 and CN-2).
- `Routs { command: "rom_right_cav", from: "0:30", to: "1:00" }` (CN-1).
- `ArmyBreaks { side: "romans", from: "3:30", to: "5:00" }` (phase 5).
- `Winner { side: "carthage" }` (outcome).

### 6.7 Assumptions to flag
- Sim `start` should be `"06:00"` with `duration_h` around 6-8 (design). Clock times are design estimates. No source gives times at Cannae.
- Phase boundaries above are sim-relative. Do not treat "09:00" or "10:00" as historical.
- The 2-hour and 4-hour windows for the Carthaginian Libyan wheel and encirclement are design estimates.

---

## 7. Scholarly disagreements (for the sim team)

1. **Roman depth:** "several times greater" (Polybius 3.113) against modern reconstructions of 8 to 16 ranks [L]. The sim should expose depth as a parameter.
2. **Roman frontage per man:** Polybius 18.29-30 (one per six feet) vs Vegetius 3.14 (three feet) [M, Sabin 2000 p. 9]. Sabin argues the legions could vary their own frontage.
3. **Cavalry timing:** Sabin says at least an hour (2000 p. 4). The overview doc says 30-60 minutes for the first break. These are compatible if the break is 30-60 minutes and the full sequence is over an hour.
4. **Roman deepening:** Terentius Varro (summarised Polybius reading) vs a shared decision by the consuls [L].
5. **Roman dead:** Polybius 70,000 vs Livy 48,200 killed [H]. The modern band is 50,000-70,000 [M].
6. **Pila at Cannae:** Zhmodikov's argument for more missile use than the "charge and swords" model allows vs the traditional view that pila were thrown only in one volley [M, via Sabin 2000 p. 12]. The sim can hold both as a parameter.
7. **Crescent and the giving way:** Sabin (p. 6) reads the salient as an exact mechanism that drew the legions into the trap. Polybius describes "giving way" in order. Whether it was a controlled retreat or a forced one is contested [M].
8. **Libyan wheel:** The overview doc says the wheel is "inward". Polybius's Greek as read says the left-wing Libyans faced right and charged the flank. The exact wheel direction is not disputed [H].

---

## 8. Changes this file makes to `docs/research/battles/cannae_hastings.md`

- Roman dead: state the Polybius 70,000 and Livy 48,200 separately, not as one band.
- Carthaginian dead: CP-C5 "< 10%" should be "8-16%" (Livy 8,000 against ~50,000).
- Varro's escape: 70 (Polybius) vs 50 (Livy). Attribute.
- CP-C1 (cavalry route in 30-60 min): keep as the first break, but add Sabin's "at least an hour" for the full cavalry sequence.
- Roman cavalry split (2,400 Roman + 4,000 allied): not supported by the Polybius text read. Remove or mark unverified.
- Numidian horse on the right and Libyan wheel: consistent with Polybius 3.113-116 as read.
