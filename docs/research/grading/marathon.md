# Grading reference: Marathon (12 September 490 BC, conventional date)

Companion to `scenarios/marathon.json` and `docs/research/conduct/marathon.md`. Scope: aims of each side, aspect weights, position and loss checkpoints for grading the sim.

Source status. Herodotus was not read verbatim this session. Two Perseus Hopper pages (Hdt. 6.112 and 6.117) returned navigation only, with no Greek or English text. A Livius page on Herodotus Book 6 (6.94-140) gave a summary with short quotations, and one search returned snippets. Quoted wording is therefore as the summary gives it, and section numbers for the Livius material are inferred.
- Livius (Herodotus bk 6, "The battle of Marathon 6.94-140"): the 192 / 6,400 figures, the Persian aims (Naxos, Euboea, Hippias), the run "about two kilometers away" [L].
- Search snippet (Godley on Perseus, via search): 6,400 Persian and 192 Athenian dead in 6.117 [S].
- Not verified this session: the Plataean dead figure (11), the seven captured ships (6.115-116), the Callimachus death (6.114), and the wing-turn detail (6.113). These are carried from the conduct doc or from memory of Herodotus and are tagged [M].

Confidence tags: **[L]** Livius summary quotes; **[S]** search snippet; **[D]** carried from the conduct doc; **[M]** memory/secondary, not checked here; **[C]** this file's reconstruction. Web searches used: 1 (plus 3 WebFetch calls, two of which returned navigation only).

---

## 1. Aims of each side

### Athenians and Plataeans (Miltiades, Callimachus)

- **Aim: fight at once, before Sparta arrives.** Herodotus 6.109-110 has Miltiades persuading the polemarch Callimachus, whose casting vote decided it, to give battle [M]. The Spartans come only after the battle (6.120) [M]. Miltiades' aim was to fight before the Persian force could be reinforced or the Spartan army arrived.
- **Aim: deploy to match the Persian front, thinning the centre.** Herodotus 6.111 says the line was extended to match the Persian front, with the centre weakened and the wings strengthened [M]. Livius summarises this as Miltiades "allows the center to be weak but strengthens the wings" [L].
- **Aim: cross the beaten zone fast.** Herodotus 6.112 has them running at the Persians, "not less than 8 stadia" [M]. Livius gives "about two kilometers away" [L]. Both sources describe a charge, not a walk all the way in.
- **Willing to pay:** a thin centre that gives ground (6.113) [M], and the run under archery.

### Persians (Datis, Artaphernes)

- **Aim: the wider campaign against Athens and Eretria.** Herodotus 6.94 (via Livius): "The Persian aims were, therefore, to conquer Naxos and the other islands, and to occupy Euboea (with its capital Eretria). They also tried to bring back Hippias to Athens" [L].
- **Aim at Marathon: land on the plain, which suited the army.** The plain was chosen on Hippias' advice (6.107) [M]. The Persians expected to fight on open ground with their missile troops and cavalry in play.
- **Willing to pay:** a centre pressed inland to defeat the Greeks in the middle (6.113) [M]. The Persians did not expect the Greek run (6.112, the Persians thought it madness) [M].

**Neither side expected the outcome.** The Persians did not foresee the run; the Greeks did not expect a charge to break the Persian centre so quickly. The sim script's first charge at 07:00 (`run` on `enemy_near` within 330 m) is a plan, which is what Herodotus describes.

---

## 2. Recommended aspect weights (0-3)

| Aspect | Weight | Justification |
|---|---|---|
| objective | **3** | Persian aims (6.94 via Livius [L]) and Greek aim to fight before Sparta (6.109-110 [M]) are attested. The outcome (Persian army broken, Athenian victory) is the most secure fact in the record [M/L]. |
| position | **1** | No source gives coordinates. The only metric is "not less than 8 stadia" (6.112 [M]) and the Persian fleet at the beach. The sim frame is derived from the JSON (Section 3). |
| event | **2** | Herodotus gives sequence (run, centre defeat, wing turn, rout to the ships, Sounion) but no clock times. The sim's 07:00 start and 07:20-07:40 contact windows are design choices [D]. |
| losses | **3** | The strongest numbers in the record: 6,400 Persian dead and 192 Athenian dead (6.117 [L/S]). Caveat: the ratio of about 33:1 is probably inflated and the Persian figure is a count of field dead, not the marsh or ship dead. Both figures are explicit, so weight 3. |
| leaders | **2** | Callimachus dies in the battle (6.114 [M]). Miltiades' role in the vote and deployment is attested [M]. The Persian commanders' fate is not recorded. Leader skill values in the JSON are design estimates [D]. |

Ready-to-paste:
```json
{"grading": {"objective": 3, "position": 1, "event": 2, "losses": 3, "leaders": 2, "note": "Aims of both sides and the outcome are attested in Herodotus (via Livius and secondary summaries); the 6,400 / 192 casualty figures are explicit but the Persian count is probably inflated, and no source gives coordinates or clock times."}}
```

---

## 3. Position checkpoints

### Coordinate frame (derived from the JSON)

- Map 3000 x 3000 m. Greek line at y 2250 (`athens_left` x 812-1234, `athens_centre` x 1234-1647, `athens_right` x 1647-2068, `plataeans` at x 756). Greeks face 0 (toward -y).
- Persian line at y 770 (`persian_w` x 718-1149, `persian_centre` x 1149-1581, `persian_e` x 1581-2067). Persians face 180 (toward +y).
- Gap between the two lines is 1480 m, matching the 8 stadia figure [M].
- `retreat_bearing`: Greek 225 (toward +y and -x, back toward Athens). Persian 60 (toward -y and +x, toward the shore and fleet).
- Marsh polygon x 1950-2600, y 150-1000. Beach x 2500-3000, y 0-1700. Sea x 2750-3000, y 0-1500. These are where the Persians flee (Pausanias: men drowned in the marsh [M]).
- The `centre_inland` zone (x 1180-1680, y 1350-1650) sits about 600-900 m behind the Persian line, not 200-400 m as the conduct doc's M6 target states (Section 6).

### Original proposals

Section 8 supersedes these four proposals. The timings and interpretations below document the earlier assumptions.

```json
{"id": "mar_centre_pushed", "grade": "B", "kind": "position", "command": "athens_centre", "at": "07:55", "pos": [1440, 1250], "tol": 250, "desc": "Athenian centre has been driven back inland from its advance, at about the point where it contacts the Persian centre. Herodotus 6.113 [M]: the Persian centre pushed the Greek centre inland, and the Greeks were pursued back in that direction. Derivation: the centre closes to the Persian line at a run from y 2250 at about 07:20-07:40 (centre_contact check), then gives 200-400 m of ground. Point 250 m short of the Persian line in the centre column of its frontage (x 1440, which is the centre of the 1234-1647 span). Tests the push-back direction, not the exact distance. Grade B: the direction is sourced, the distance is the conduct doc's M6 design window."}
```

```json
{"id": "mar_right_closes", "grade": "B", "kind": "position", "command": "athens_right", "at": "08:20", "pos": [1550, 950], "tol": 250, "desc": "Athenian right wing has turned inward on the Persian centre's eastern flank and is closing in. Herodotus 6.113 [M]: on each wing the Greeks prevailed, and the wings then turned on the Persian centre from the flanks. Livius 6.113 [L]: the wings attack the Persian centre from the rear. Derivation: the right wing's frontage (x 1647-2068) turned to face the centre's east flank (x 1450-1581), at about y 950, which is 180 m behind the Persian line. This is a wheel-in position, not a script target. Time: about 45 min after the centre push, within the M7 window (wing envelopment 60-90 min after contact, conduct doc)."}
```

```json
{"id": "mar_left_closes", "grade": "B", "kind": "position", "command": "athens_left", "at": "08:20", "pos": [1300, 950], "tol": 250, "desc": "Athenian left wing has turned inward on the Persian centre's western flank and is closing in. Herodotus 6.113 [M]: the wings on each side prevailed, then turned on the centre. Derivation: left wing frontage (x 812-1234) turned in to x 1300, at y 950, which faces the Persian centre's west flank (x 1149-1450). Same timing window as mar_right_closes, so the two wings should be symmetrically placed. A wing check, not a script target."}
```

```json
{"id": "mar_persian_centre_flees", "grade": "C", "kind": "position", "command": "persian_centre", "at": "09:15", "pos": [2100, 450], "tol": 350, "desc": "Persian centre has broken and retreated east toward the marsh and the shore. Herodotus 6.114-116 [M]: the Persians fled to the ships and the Athenians pursued them to the shore; Pausanias (1.32 [M]) records men drowning in the marsh. Derivation: marsh polygon centre (x 2250, y 575) and the marsh edge at the shore (x 2050-2550, y 150-1000). Retreat bearing 60 (toward -y, +x). The sources give direction only, so grade C. Tolerance wide because the marsh is a large zone."}
```

What is not checkpointed, and why: the Persian west and east wings routing (`persian_w`, `persian_e`). Herodotus gives sequence only (wings first, 6.113 [M]) and no distance. The `persian_w_routs` and `persian_e_routs` checks in the JSON already test timing. The Athenian pursuit to the ships (6.115) has no coordinate. The `plataeans` line (the far left wing) is not checkpointed: its only script order is the attack and the wing turn, and no source gives its position beyond "on the left" (6.111 [M]).

---

## 4. Killed checks

### Starting strength (sum of count x men from `marathon.json`)

Persian (`persian_army`):
- persian_w 8 x 1000 = 8,000
- persian_centre 8 x 1000 = 8,000
- persian_e 9 x 1000 = 9,000
- **Total 25,000** (matches the 20,000-25,000 modern band in the conduct doc)

Greek (`greek_army`):
- plataeans 1 x 1000 = 1,000
- athens_left 4 x 900 = 3,600
- athens_centre 2 x 900 = 1,800
- athens_right 4 x 900 = 3,600
- **Total 10,000** (9,000 Athenians plus 1,000 Plataeans, per Pausanias, Plutarch, Nepos [D])

Assumption: `count` is the number of elements and `men` is men per element, as in the pydna file. Each of the eight Persian centre elements represents one 1,000-man battalion.

### Source figures against sim strength

| Quantity | Source | Figure | Fraction of sim start |
|---|---|---|---|
| Persian dead on field | Herodotus 6.117 [L/S] | 6,400 | 6,400 / 25,000 = **0.256** |
| Persian dead, all causes | Herodotus 6.117 [L/S] | 6,400 counted dead, marsh and ship dead not counted | at least 0.256 |
| Athenian dead | Herodotus 6.117 [L/S] | 192 | 192 / 10,000 = **0.0192** |
| Athenian + Plataean dead | Herodotus 6.117 [M] | 192 + 11 (Plataeans, unverified) | 203 / 10,000 = **0.0203** |
| Persian : Athenian dead | derived | 6,400 / 192 | **33.3:1** |

Caveat: the 33:1 ratio is probably exaggerated. Livius [L] notes the figures as "suspicious", and the conduct doc's M11 band (20:1 to 40:1) follows the same reading. The Persian count is the field dead only, so it is a lower bound for total Persian losses in the sim.

### Checks

```json
{"id": "mar_pers_killed", "grade": "A", "kind": "losses", "side": "persian", "count": "killed", "min": 0.22, "max": 0.30, "desc": "Persian dead 5,500-7,500 of 25,000 (0.22-0.30). Herodotus 6.117 [L/S]: 6,400 = 0.256. Band is symmetric around the source figure, with a small margin for marsh dead being counted separately. The existing persian_losses check (min 0.22, max 0.6) is consistent; this tightens it to the source count."}
```

```json
{"id": "mar_greek_killed", "grade": "B", "kind": "losses", "side": "greek", "count": "killed", "min": 0.012, "max": 0.03, "desc": "Greek dead 120-300 of 10,000 (0.012-0.03). Herodotus 6.117 [L/S]: 192 Athenians = 0.0192; with 11 Plataeans (unverified [M]) 203 = 0.0203. Band covers both with margin. The existing greek_losses (max 0.05) and greek_losses_floor (min 0.006, max 0.05) are consistent; the tighter band is a grade-B refinement. Grade B because the Plataean figure is unverified."}
```

No command-level killed check is given: none of the sources gives per-tribe or per-wing losses, so any band would be a design value rather than a grading fact.

---

## 5. Ready-to-paste grading

```json
{"grading": {"objective": 3, "position": 1, "event": 2, "losses": 3, "leaders": 2, "note": "Aims of both sides and the outcome are attested in Herodotus (via Livius and secondary summaries); the 6,400 / 192 casualty figures are explicit but the Persian count is probably inflated, and no source gives coordinates or clock times."}}
```

---

## 6. Issues raised in the original proposal

1. **Centre push depth.** The `centre_inland` zone at y 1350–1650 lies 580–880 m inland of the Persian line. The earlier 200–400 m estimate used a different scale. The current checks record the Greek centre breaking and the Persian centre advancing an estimated 300 m.
2. **Run distance.** Herodotus 6.112 gives a lower bound of eight stades. The original walk followed by a run was superseded by `quick` followed by `run` over the last bowshot, a default gap of 250 m. The actual change of pace remains uncertain.
3. **Persian army size.** The scenario uses 25 bodies of 1,000 men, eight on the west wing, eight in the centre and nine on the east wing. This division is a design choice.
4. **Plataean dead.** The figure 11 is from secondary references only, not from the Greek text. Flagged as [M] in Section 4.
5. **Persian ships.** Herodotus 6.113–115 reports the pursuit and seven ships taken. The ground and contact checks cannot count ships.
6. **Callimachus.** Herodotus 6.114 records his death. The grade C interval of 07:25–09:30 is estimated.

---

## 7. Source list

- Herodotus 6.94, 6.102-120: Perseus Hopper (https://www.perseus.tufts.edu/hopper/text?doc=Hdt.+6.112 and ...6.117). Both returned navigation only this session; the Godley text was not retrieved verbatim.
- Livius, "Herodotus, bk 6, logos 19" (https://www.livius.org/sources/about/herodotus/herodotos-bk-6-logos-19/): 6.94 aims, 6.117 casualties, run distance, Persian-centre and wing detail [L].
- Search snippets for 6.117 (Godley via Perseus, and secondary reference pages): 6,400 / 192 [S].
- Conduct doc: `docs/research/conduct/marathon.md` (sections 1, 4, 5, 8 and 10), for the modern bands and M6-M11 targets [D].

---

## 8. Disposition keyframes (realism review, 2026-11-30)

Herodotus 6.111-117 was read this time in Godley's Loeb text (Greek and English, vol. III), so the facts below are **[V]** (verified in the source text) unless tagged **[S]** (secondary) or **[D]** (design). This section supersedes the position checkpoints of section 3: `mar_centre_pushed`, `mar_right_closes`, `mar_left_closes`, `mar_persian_centre_flees` and the zone check `centre_pushed` were removed (see "Corrections" below for why).

### Map frame (from the scenario's own features)
- The map is the plain rotated so that the Greek advance runs north (−y). The sea and the beach where the fleet lay are east (x > 2500; refuge 2680,950), the Great Marsh north-east (x 1950-2600, y 150-1000), Agrieliki and the Greek camp south-west (ridge and hill at x < 450). "Inland" (Hdt 6.113: *es tēn mesogaian*) is therefore south / south-west, back toward the Greek start line.
- Greek line y 2250, Persian line y 770: 1,480 m, Herodotus' "not less than 8 stades" (6.112 [V]).

### Timeline
| Moment | Sources | Sim time |
|---|---|---|
| Deployment | Callimachus on the right, tribes in order, Plataeans on the left (6.111 [V]); line equal in length to the Median line, centre "a few ranks deep", wings strong (6.111 [V]); 4 / 8 ranks (Hammond, Lazenby [S]) | 07:00 |
| The run | Let go, the Athenians charged at a run (*dromōi*) across ≥ 8 stades (6.112 [V]); the Persians prepared to receive them where they stood (6.112 [V]) | 07:00-07:15 |
| Contact | whole line; 8 stades at 1.6-2.5 m/s = 10-15 min | 07:15-07:20 |
| Long fight; wings win | "For a long time they fought" (6.113 [V]); on each wing Athenians and Plataeans won and *let the routed flee* (6.113 [V]) | ~07:45-08:00 |
| Centre broken | the Persians and Sacae beat the centre, *broke* it (*rhēxantes*) and pursued inland (6.113 [V]) | ~07:50-08:05 |
| Wings converge | they drew both wings together and fought those who had broken the centre, and won (6.113 [V]) | ~08:05-08:30 |
| Pursuit to the sea | followed the fugitives, cutting them down, to the sea; called for fire and seized ships; took seven (6.113-115 [V]); Callimachus and Stesilaus fell there (6.114 [V]) | ~08:30-09:30 |
| Dead | 6,400 Persians, 192 Athenians (6.117 [V]) | end |

### Keyframes and their sigmas

For a [relative position](../audit/relative_ancient.md#marathon), the uncertainty scales the distance outside the stated bounds. The original coordinates remain plotting aids. Every time and interval other than the eight-stade lower bound is a reconstruction.

| id | command | at | components (value ± sd) | basis |
|---|---|---|---|---|
| mar_d0_greek | greek_army | 07:00 | facing 0±10, front 1400±150, spread 0±10 | 6.111 [V]; 10,000 men, wings 8 / centre 4 deep [S] = 1,475 files × 0.9-1.0 m |
| mar_d0_persian | persian_army | 07:00 | at least 1480 m north of `greek_army` on y, sd 100, facing 180±10, front 1400±200, spread ±10 | 6.111-112 [V]; depth not given |
| mar_d0_centre | athens_centre | 07:00 | facing 0±10, front 410±100, depth 4±2 | 6.111 "few ranks" [V], 4 [S] |
| mar_d1_greek | greek_army | 07:20 | aligned on x with `persian_army`, 0–20 m south, sd 120, facing 0±15, front 1400±150, spread ±15 | 6.112 [V] run + contact |
| mar_d1_persian | persian_army | 07:20 | pos (1392,770)±100, facing 180±15, front 1400±200, spread ±15 | 6.112 [V] received standing |
| mar_d1_plataeans | plataeans | 07:20 | 0–20 m south of `persian_w`, within 220 m, sd 100, facing 0±10 | 6.111 [V] far left |
| mar_d1_right | athens_right | 07:20 | 0–20 m south of `persian_e`, within 245 m, sd 100, facing 0±10 | 6.111 [V] polemarch right |
| mar_d2_left / mar_d2_right | athens_left / athens_right | 07:50 | pos on the Persian wings' ground ±150 | 6.113 [V] let the routed flee |
| mar_d3_pcentre | persian_centre | 08:05 | pos (1365,1070)±250, facing 180±30 | 6.113 [V] broke through, pursued inland; distance not given |
| mar_d3_left | athens_left | 08:05 | west of `persian_centre`, within 250 m, sd 250, facing 110±45 | 6.113 [V] wings drawn together on the centre |
| mar_d3_right | athens_right | 08:05 | east of `persian_centre`, within 250 m, sd 250, facing 250±45 | same |
| mar_d4_sea | greek_army | 09:30 | pos (2550,950)±300 | 6.113-115 [V] to the sea and the ships |

The engine records deployment at 07:00. The Greek setup observations measure the whole line and the shape of `athens_centre`. The Persian setup observation uses `greek_army` as the reference for the minimum separation. At 07:20 the Greek position subjects are `greek_army`, `plataeans` and `athens_right`. The first covers the whole army. The central Athenian command has its own contact checks, `centre_contact` and `k_centre_first`.

### Corrections to earlier research
- **The Greek centre was broken, not merely pushed back.** 6.113 [V]: *kata touto men dē enikōn hoi barbaroi kai rhēxantes ediōkon es tēn mesogaian*, "here the foreigners prevailed and broke the Greeks, pursuing them inland". The checkpoint `centre_not_broken` (routs never) contradicted the text and is replaced by `centre_broken` (athens_centre routs ≥ 50% between 07:20 and 08:30).
- **The wings did not pursue.** 6.113 [V]: "they suffered the routed of their enemies to fly". The scenario gave the wings `pursue: true`, which sent Callimachus' wing off into the marsh after the Persian east wing; now `false`.
- **The wings converge.** Herodotus 6.113 describes the successful wings drawing together against the Persian centre after it pursued inland. The three orders address `plataeans`, `athens_left` and `athens_right`. Their issuer and triggers are reconstructed. The 08:05 positions measure the two Athenian wings relative to `persian_centre`. The subsequent engagement check includes the Plataeans too.
- **The run.** 6.112 [V] says they charged at a run over the 8 stades; it does not say they walked first. The scenario's walk-then-run is now a sustained jog (engine `quick` pace, 1.58 m/s) with the all-out `run` kept for the last bowshot; a full-effort run over 1,480 m (tested) exhausted the hoplites and lost the battle in 1 of 3 seeds, which is not what any source says happened. Whether *dromōi* means the whole 8 stades (Krentz 2010 [S]) or only the last ~200 m (Hammond, Lazenby [S]) is unresolved.
- **The pursuit to the ships** is now an order (6.113-115 [V]); the four commands make for their own stretch of the beach.
- Herodotus 6.111 places the Plataeans on the left and describes a centre only a few ranks deep. Four and eight ranks are modern estimates.

## Contact keyframes (scoring review, 2026-12-01)

Engagement keyframes (`"kind": "engagement"`, aspect `contact`, default battle weight 3) grade who fought whom and when: a command or list of commands on each side, and the expected state, `engaged` through a window, `not_engaged` through a window, or `first_contact` at a time, each with a one-sigma timing uncertainty `sd` in minutes. Scoring (README, Fidelity): z = timing miss / sd, closeness exp(-z^2/2); for a window the miss is the minutes of the window that do not match (read as the equivalent timing shift). Contact means the bodies touch (the engine's contact list, fugitives being cut down included); `missile` means hits by shot or arrows; `any` either. A lull of up to 3 minutes is still the same fight. The pairings are the sources' own; the clock times are the scenario's frame, as for the disposition keyframes, and their uncertainty is in the sd.

Pairings from Herodotus 6.111-117 [V] (Godley's Loeb). The Greek wings and centre met the Persian line together after the run; the wings won and let the routed flee; the Persians and Sacae broke the Greek centre; the wings closed on them; then the pursuit to the ships. Clock times as in the disposition section (advance 07:00, contact 07:15-07:20).

| id | a | b | state | timing (sd, min) | mode / face | grade |
|---|---|---|---|---|---|---|
| `k_centre_first` | athens_centre | persian_centre | first_contact | first contact 07:15 (8) | melee | A |
| `k_right_first` | athens_right | persian_e | first_contact | first contact 07:15 (8) | melee | B |
| `k_left_first` | plataeans, athens_left | persian_w | first_contact | first contact 07:15 (8) | melee | B |
| `k_centre_fight` | athens_centre | persian_centre | engaged | 07:20-07:45 (15) | melee | B |
| `k_wings_let_go` | athens_right | persian_e | not_engaged | 08:00-08:25 (15) | melee | B |
| `k_wings_on_centre` | plataeans, athens_left, athens_right | persian_centre | engaged | 08:10-08:30 (20) | melee | A |
| `k_pursuit_sea` | greek_army | persian_army | engaged | 08:40-09:15 (20) | melee | B |

Derivations (the `desc` of each keyframe carries the same citation):

- `k_centre_first`: The Greek centre reaches the Persians and Sacae after 8 stades at a run (Hdt 6.112 [V]); 1,480 m at 1.6-2.5 m/s is 10-15 min. sd 8 min covers the walk-or-run dispute (Krentz vs Hammond [S]).
- `k_right_first`: Callimachus' right meets the Persian east wing with the whole line (Hdt 6.111-112 [V]).
- `k_left_first`: The Plataeans and the left tribes meet the Persian west wing with the whole line (Hdt 6.111-112 [V]).
- `k_centre_fight`: 'For a long time they fought' before the Persians and Sacae broke the Greek centre (Hdt 6.113 [V]). Window: contact to the break; the length is unsourced, design.
- `k_wings_let_go` samples the right wing against `persian_e` during the estimated pause in pursuit (Herodotus 6.113). It cannot establish the behaviour of the other wing.
- `k_wings_on_centre`: The wings 'drew together and fought those who had broken the centre', and won (Hdt 6.113 [V]). Window: disposition mar_d3_* (08:05) onwards, design.
- `k_pursuit_sea`: The Greeks follow the Persians to the sea 'hewing them down', call for fire and take seven ships (Hdt 6.113-115 [V]). Contact with fugitives counts. Window: design, after the centre's defeat.

## Scoring review (2026-12-01)

Changes from the scoring bug hunt (README, Fidelity; `docs/research/audit/scoring_report.md`).

Keyframes moved to the `setup` aspect (weight 0: reported, not scored), because they test the scenario file or the script, not the simulation:

- `mar_d0_greek`: deployment (at the start)
- `mar_d0_persian`: deployment (at the start)
- `mar_d0_centre`: deployment (at the start)

Loss checks whose source figure is of the dead now count the dead alone (`"count": "killed"`): `greek_losses`, `greek_losses_floor`, `ratio`.
