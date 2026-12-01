# Gaugamela (331 BC): realism review

Reviewer group rvH, 2026-11-30. Scenario `scenarios/gaugamela.json`. The derivation of every keyframe is in `docs/research/grading/gaugamela.md` section 8.

Sources:
- **[V]** read this session: Arrian *Anabasis* 3.8-14 (Chinnock, Wikisource), Curtius 4.12-16 (Latin, LacusCurtius) and Diodorus 17.55-61 (Welles' Loeb, LacusCurtius).
- **[D]** Arrian 3.15, from the conduct doc.
- **[S]** modern standard values: Asclepiodotus for the 16-deep phalanx, Polybius 18.29 for file widths.
- **[C]** reconstruction.

## 1. Documented timeline

| # | Moment | What the sources say | Map anchor |
|---|---|---|---|
| 1 | Deployment | **Macedonian order, right to left:** the Companions (Cleitus' royal squadron first), the hypaspists, then the taxeis of Coenus, Perdiccas, Meleager, Polyperchon, Amyntas (under Simmias) and Craterus, then the allied Greek horse and the Thessalians. A second line stands behind, to face about if surrounded. Angled flank guards on both wings (Arrian 3.11.8-3.12.5 [V]; Diodorus 17.57.1-4 [V]; Curtius 4.13.26-32 [V]).<br>**Persian:** Bessus holds the left, with the Scythian horse, about 1,000 Bactrians and 100 chariots in front. Darius is in the centre with the Kinsmen, the Apple-bearers and the Greek mercenaries, with 15 elephants and 50 chariots in front. Mazaeus holds the right, with the Armenians and Cappadocians and 50 chariots in front (Arrian 3.11.3-7 [V]; Curtius 4.12.6-12 [V]).<br>**Overlap:** the Persian line overlaps the Macedonian line on both wings (Arrian 3.13.1 [V]; Diodorus 17.57.5 [V]). | Macedonians at y 3000 facing north; Persians at y 1700 facing south; levelled zone x 1700-4900 |
| 2 | Oblique march | **Alexander:** "led his own army more towards the right ... almost entirely got beyond the ground which had been cleared and levelled" (Arrian 3.13.1-2 [V]); "agmen obliquum incedere iubet" (Curtius 4.15.1 [V]); "advancing obliquely" (Diodorus 17.57.6 [V]); "on both flanks he kept his wings back" (Diodorus 17.57.5 [V]).<br>**Persians:** "marched along parallel with him" (Arrian 3.13.1 [V]); "Dareus quoque eodem suum obvertit" (Curtius 4.15.2 [V]). | Right wing to the east edge of the levelled zone (x 4900) |
| 3 | The right-flank cavalry fight and the chariots | The front ranks of the Persian left ride round Alexander's right. Menidas is beaten, then Aristo and the Paeonians, then the Bactrians, in a general cavalry fight (Arrian 3.13.2-4 [V]). The chariots are disabled by Balacrus' javelin-men or let through open files (Arrian 3.13.5-6 [V]; Diodorus 17.58.2-5 [V]; Curtius 4.15.14-17 [V]). | East of the Macedonian right |
| 4 | Gap and wedge | **The gap:** the Persian horse sallying to help the encirclers left a gap in the Persian front.<br>**The charge:** Alexander wheeled into the gap, with the Companions and the phalanx beside them in a wedge, "straight towards Darius himself" (Arrian 3.14.1-2 [V]). Curtius has "rarior acies ... laxatos ordines invadit" (4.15.20 [V]) and Diodorus has him ride "hard against Dareius" (17.60.1 [V]).<br>**Darius flees** first (Arrian 3.14.3 [V]; Curtius 4.15.32 [V]). | Darius' post in the Persian left-centre |
| 4b | Macedonian gap, baggage, Mazaeus | **Simmias:** halts his taxis because the left is hard pressed. Indian and Persian horse ride through the gap to the baggage, where the second line faces about and falls on them (Arrian 3.14.4-6 [V]).<br>**Mazaeus:** rides round Parmenion's left and attacks him in the flank (Arrian 3.14.6 [V]; Diodorus 17.60.5-8 [V]). He also sends 1,000 horse at the baggage (Curtius 4.15.5 [V]; Diodorus 17.59.5-8 has 3,000 [V]). | Left end of the phalanx; Parmenion's flank |
| 5 | Flight and pursuit | Persian centre breaks; Alexander pursues, then turns back on Parmenion's call (Arrian 3.15 [D]; Diodorus 17.60.7 has the messengers fail to find him [V]). | north of the Persian line |

Decisive action: the Companion wedge into the Persian left-centre at Darius.

## 2. What the sim showed before the fix (seeds 1-3, f71344b)

![07:00 before](../../img/review/gaugamela_0700_before.png)
![07:45 before](../../img/review/gaugamela_0745_before.png)
![08:30 before](../../img/review/gaugamela_0830_before.png)

Per-command dispositions, seed 1 (centre x,y; facing):
- **07:00:** the right wing is at (4657, 2412), 280 m west of its start. The phalanx is at (3601, 2382), 190 m west and 620 m forward. The left is at (2651, 3008): it has not moved. The Persians have not moved.
- **07:45:** the phalanx's left end (Simmias) is 600 m ahead of Parmenion's wing.

## 3. Discrepancies

| Moment | Sources | Sim (before) | Cause | Fix |
|---|---|---|---|---|
| 2 | The army moves right, the right wing almost off the levelled ground (Arrian 3.13.1-2; Curtius 4.15.1; Diodorus 17.57.6 [V]) | Move targets took the right wing 280 m and the phalanx 190 m to the **left**. The `oblique` zone check passed only because the zone also covered a straight advance. | (a) orders | Targets: each command's centroid moved 400 m east, plus the advance. The right wing now ends at x 5300-5400, beyond the levelled ground's edge (x 4900). |
| 2 | Wings held back, the whole line advances (Diodorus 17.57.5 [V]) | Parmenion's wing held at its start line while the phalanx marched 620 m ahead, leaving a 600 m step and a gap between the left and the centre that no source has | (a) orders | The left moves 400 m east and 360 m forward, ending 250 m behind the phalanx (an echelon, [C]). |
| 2 | Persians march parallel and Darius stays opposite Alexander (Arrian 3.13.1; Curtius 4.15.2; Diodorus 17.58.1 [V]) | Persians stood still. With the Macedonian shift fixed (first pass), the Companions ended 1.5 km east of Darius; Alexander was killed in 1 of 3 seeds and the Persians won in 1 of 3. | (a) missing order | New order: `per_army` moves 400 m east (the chariots keep their own hold). The ride-round waypoints, Alexander's attack point and the taxeis' points toward Darius are moved with it. Mazaeus' target follows the Macedonian left to where it now stands. |
| 1-5 | No coordinates in any source | `gau_simmias_halt`, `gau_comp_contact` and `gau_centre_flight` used pre-shift coordinates (Simmias "holds" at his deployment point 600 m behind where the sources put the halt) | research error | Replaced by 14 disposition keyframes. |
| 3 | A cavalry fight on the right flank | Present. The Scythians and Bactrians ride round and fight the right wing's light horse. | none | none |
| 4 | Simmias halts and fights for the left (Arrian 3.14.4) | He halts facing west-north-west and stands idle all day; `gap` (contact) fails in every run, before and after | (b)/(c): the hold order has no target, and Mazaeus never reaches him | Not fixed. The keyframe tests where he halts, which now matches. |
| 4b | Second line faces about and clears the baggage (Arrian 3.14.5 [V]) | The rear guard (Thracians and Cretans) does it; the second line never turns. The baggage camp is 1.4 km behind the line, while Arrian 3.14.5 implies it lay just behind the double phalanx (Curtius 4.13.35 "haud procul acie" [V]). | (a) orders and camp position | Tried an order for the second line too: fidelity fell 4 points (within noise) and Alexander-survives fell from 8/8 to 6/8, so it was reverted. Left as a remaining item. |
| 4b | Mazaeus takes Parmenion in flank (Arrian 3.14.6) | Mazaeus stops 600-1,000 m west of the left's end (z ≈ 1.6 on position at 07:45) | (b)/(c) cavalry envelopment stops short | Not fixed. |
| 2-4 | One phalanx line (Arrian 3.13-14) | Taxeis at random angles: phalanx facing spread 42-56° at 07:00 | (b) front fragmentation (owned by the engine-realism agent) | Reported. `gau_d0700_mac_phalanx` fails on spread (z 2.8). |
| 1 | Persian facing | The grading doc said the Persians faced north. They face 180 (correct). | research error | Note corrected. |

## 4. Fixes made
- Script targets for `mac_right`, `mac_phalanx` and `mac_second` moved 400 m east (they had moved the army west). `mac_left` now advances in echelon instead of holding.
- New order: the whole Persian army moves parallel, 400 m east. Points that depend on the shift (the ride-round waypoints, Alexander's attack point, the taxeis' targets, Mazaeus' target) are moved with it. Every changed order cites its source in its `note`.
- 14 disposition keyframes (deployment, oblique, right-flank fight, the gap and the wedge, Simmias, Parmenion and Mazaeus, after the flight) replace three stale position checks.
- Grading notes corrected: Diodorus is now read and verified, and the "Persians face north" error is removed.

After:
![07:00 after](../../img/review/gaugamela_0700_after.png)
![07:45 after](../../img/review/gaugamela_0745_after.png)
![08:30 after](../../img/review/gaugamela_0830_after.png)

## 5. Numbers

Fidelity, 8 local seeds:

| variant | battle fidelity | disposition closeness |
|---|---|---|
| f71344b scenario, old checkpoints | 75.4 | - |
| f71344b scenario data with the new keyframes | 77.9 | 56.2 |
| fixed scenario with the new keyframes | **93.4** | **83.3** |

Non-disposition checks, old data → fixed data (8 seeds):
- mac_win 87.5 → 100%
- per_breaks 62.5 → 100%
- darius_flees 50 → 87.5%
- alexander_survives 75 → 100%
- chariots_l 0 → 62.5%
- parmenion_holds 87.5 → 100%
- No check got worse except `gau_centre_flight`, which was removed as stale.

Realism audit, mean of seeds 1-6, before → after:

| metric | before | after |
|---|---|---|
| overlap | 0.327 | 0.127 |
| xcross | 0.162 | 0.075 |
| face_pct | 29.7 | 27.3 |
| rout_thru | 0.633 | 0.483 |
| drift | 0.198 | 0.202 (no change) |

Pod A/B, 4 seeds, the f71344b scenario data with the new keyframes (`rvH_base`) against the fixed scenarios (`rvH_fix`): gaugamela 83.6 → 93.0, hydaspes 78.9 → 86.0, cynoscephalae 72.0 → 72.4. The summed delta is +17.4, inside podab's 4-seed threshold of ±24 for one group, but every battle moves up.

## 6. Remaining issues
- **Engine (b):**
  - Front fragmentation of the phalanx during the oblique (engine-realism agent).
  - Mazaeus' envelopment stops short of Parmenion's flank.
  - Simmias' halted taxis never fights.
- **Data (a), left open:**
  - The baggage camp is about 1.4 km behind the line, while the sources put it close behind.
  - The second line does not face about.
  - The scenario puts 3,000 allied hoplites in the front line between the Odrysian horse and Craterus. Arrian and Diodorus have only cavalry there; the Greek infantry was in the second line (Arrian 3.12.1). This adds about 200 m of front.
