# Cannae (216 BC): realism review

Reviewer group rvR, 2026-11-30. Scenario `scenarios/cannae.json`. The derivation of every keyframe is in the "Disposition keyframes" section of `docs/research/grading/cannae.md`.

Sources:
- **[V]** Polybius 3.113-117 (Shuckburgh) and Livy 22.45-49 (Spillan), both read in full from the Perseus TEI texts.
- **[S]** Goldsworthy, *Cannae* (Cassell 2001), "Initial deployment": frontages (Roman first line 1,050-1,500 m, Roman horse 360 m, allied horse 540 m, each army about 2 km), the Libyans behind the ends of the main line, the distance between the armies "within a kilometre". Sabin, *JRS* 90 (2000) p. 4 for the length of the cavalry action.

## 1. Documented timeline

| # | Moment | What the sources say | Map anchor |
|---|---|---|---|
| 1 | Deployment | Romans face south; Roman horse on the right along the river, the legions with maniples "closer together than usual" and deeper than their front, allied horse on the left, light troops in front (Polybius 3.113.2-5; Livy 22.45.6-7 [V]). Carthaginians face north: Iberian and Celtic horse on the left "close to the river ... opposite the Roman cavalry", half the Libyans, the Iberians and Celts in alternate companies, the other half of the Libyans, the Numidians on the right (Polybius 3.113.6-7, 3.114.4; Livy 22.46.1-3 [V]). The central companies advanced into a crescent, convex toward the Romans (Polybius 3.113.8), the centre "projected a little" (Livy 22.47.7 [V]). | Aufidus x 1590-1640; army axis x 2585 |
| 2 | Cavalry by the river | Front to front, no room to manoeuvre between the river and the infantry; the men dismount; the Roman horse is all but destroyed and chased along the river (Polybius 3.115.2-4; Livy 22.47.1-3 [V]). | x 1650-2000 |
| 3 | Infantry contact | About the end of the cavalry fight (Livy 22.47.4). The centre engages first because the crescent is convex; the Celts stand "for a short time", then give way; the Romans close in from the wings toward the centre (Polybius 3.115.5-7 [V]). | crescent front |
| 4 | The Libyan wheel | The Romans follow so far that the Libyans are on their flanks; the right Libyans face left, the left Libyans face right and charge (Polybius 3.115.8-11; Livy 22.47.6-8 [V]). | crescent ends |
| 5 | Hasdrubal's ride | Hasdrubal comes "from the left to the support of the Numidians"; the allied horse flees; he leaves the pursuit to the Numidians and charges the legions' rear "squadron after squadron" (Polybius 3.116.5-8 [V]; Livy 22.48.5-6). | behind the Roman army |
| 6 | The ring | Maniples face about; the outer files fall and the circle contracts; Paullus, Atilius and Servilius killed (Polybius 3.115.12, 3.116.9-11 [V]). | inside the crescent |

## 2. What the sim showed before (seed 1, f71344b)

| 06:30 | 07:30 | 08:15 | 09:30 |
|---|---|---|---|
| ![](../../img/review/cannae_0630_before.png) | ![](../../img/review/cannae_0730_before.png) | ![](../../img/review/cannae_0815_before.png) | ![](../../img/review/cannae_0930_before.png) |

## 3. Discrepancies

| Moment | Sources | Sim (before) | Cause | Fix |
|---|---|---|---|---|
| 1 | Carthaginian horse on the river opposite the Roman horse (Polybius 3.113.6) | Hasdrubal at x 2139-2379, 500 m from the river, in front of the Roman right legions; the cavalry fight was fought there | (a) positions | Hasdrubal to x 1660-1935 |
| 1 | The two lines face each other, each about 2 km (Goldsworthy) | The whole Carthaginian line centred 285-430 m east of the Roman line; the crescent apex faced the Roman left-centre, the Numidians half off the allied horse | (a) positions (noted in the 2026 deep dive, not applied) | Carthaginian infantry re-centred on the army axis; Numidians opposite the allied horse |
| 1 | Roman first line 1,050-1,500 m, allied horse 540 m (Goldsworthy) | Legions 840 m with 1 m intervals; allied horse 245 m | (a) frontage | 30 m maniple pitch (10 m intervals): 1,200 m; allied horse 540 m |
| 1 | Celts and Iberians in alternate companies (Polybius 3.114.4), a thin line (3.115.7; Livy 22.47.5), centre "projected a little" (Livy 22.47.7) | Four blocks (Iberians at the ends), two lines of 24 ranks (48 deep), bulge 280 m with the end blocks facing 60 degrees off | (a) formation | One line of alternating companies, 24 ranks, 120 m bulge |
| 3 | Each legion closes with the enemy across its own front; the wings engage after the centre (Polybius 3.115.7) | All three legion commands ordered to attack `car_centre`: the wings marched 200-480 m inward before contact and stacked on the apex | (a) orders | Right and left legions attack the Iberians and Celts before them (`car_iber_w`, `car_iber_e`); the centre attacks `car_centre` |
| 3 | The legions stand and push; the Celts give way after a short time | The legions routed within 5-30 minutes of contact (seed 1: 40 maniples routing 07:06-07:36 at 1.3% loss) | (b) the principes and triarii, with no interval to keep station, pressed on the hastati's backs (`press_k`) and crushed them: hastati cohesion 1.0 → 0.13 in 8 minutes while the Gauls stayed at 0.99. Repro: f71344b, `battlesim timeline scenarios/cannae.json --seed 1 --trace "Hastati C 4"`, 07:03-07:12; with `BSIM_TUNE='{"press_k":0}'` the same maniple holds at cohesion 0.99 | Avoided by the sourced interval (10 m = half a maniple front: the supports keep station, `covering_friend`). The engine issue remains for any closed-up line: see the engine report below |
| 3-4 | The Celts give way; the Romans follow into the crescent (Polybius 3.115.5-8; Livy 22.47.5-6) | After the fix the hastati and Celts fight to a standstill for 1.5 h: neither gives ground (Hastati C 7 at y 1968 from 06:54 to 08:30, 15 casualties) | (b) the push contest counts only the front body's own ranks: the supporting lines add no weight (Polybius 3.115.5 "overpowered by the weight of the heavy-armed lines"; Livy 22.47.4 "those who formed the rear urging forward") | Not fixed (engine) |
| 4 | Libyans wheel onto the flanks | The Libyans never move (their trigger is the Romans entering the pocket, which never happens) | follows from the row above | Not fixed; the d0815/d0930 Libyan keyframes fail and record it |
| 2/5 | The allied horse is kept occupied by the Numidians and breaks only when Hasdrubal comes (Polybius 3.116.5-6) | The allied horse chases the evading Numidians into the Libyans and is broken by 07:00-07:10 | (b) close-order horse pursuing evading javelin horse runs on into formed foot | Not fixed (engine) |
| 5 | Hasdrubal on the legions' rear, facing south | Hasdrubal's squadrons scatter; at 08:30 his formed remnant faces east or north | (b)/(c) | Not fixed; d0830 fails |
| 6 | The Romans are killed where they stand | Seed 2: Roman bodies flee and rally stacked in the NE map corner (93 overlapping pairs per snapshot) | (b) fugitives stuck at the map edge (engine-realism agent) | Reported |

## 4. Fixes made
- Deployment re-derived from the river and Goldsworthy's frontages (scenario `note` fields on `rom_army`, `rom_inf_r`, `rom_cav_l`, `car_cav_l`, `car_centre`, `car_lib_w`, `car_cav_r`).
- The crescent as one line of alternating Celtic and Iberian companies, 24 ranks, chord ~1 km, bulge 120 m.
- Each Roman legion command attacks the enemy across its own front.
- Zones `rom_rear` and `pocket`, Hasdrubal's `via` and his rear-strike target moved with the frame.
- 29 disposition keyframes at 06:30, 07:00, 07:30, 07:45, 08:15, 08:30 and 09:30. The three old position checks are replaced.

After (seed 1):

| 06:30 | 07:30 | 08:15 | 09:30 |
|---|---|---|---|
| ![](../../img/review/cannae_0630_after.png) | ![](../../img/review/cannae_0730_after.png) | ![](../../img/review/cannae_0815_after.png) | ![](../../img/review/cannae_0930_after.png) |

At 07:30 and 08:15 the legions stand in one line along the whole crescent, the principes and triarii keep their stations behind, and Hasdrubal's horse is back from the river.

## 5. Numbers

Fidelity, 8 local seeds (seeds 1-8):

| variant | battle fidelity | disposition closeness |
|---|---|---|
| f71344b scenario, old checkpoints | 78.8 | - |
| f71344b scenario data with the new keyframes | 73.3 | 37.5 |
| fixed scenario with the new keyframes | **81.7** | **73.1** |

Other checks that moved by at least one seed in eight (old data → fixed data): car_losses 25 → 38%, ratio 25 → 38%, lib_w_contact 62 → 75%; rom_losses 62 → 38%, lib_e_contact 50 → 0%, rom_army_breaks 50 → 38%, paullus_killed 62 → 50%, rom_captured 100 → 75%, car_killed 50 → 38%. The Romans now fight longer and fewer are destroyed: with no Gallic give and no Libyan wheel (engine, section 3) the ring never closes.

4-seed variants on the new keyframes: all three legions attacking `car_centre` 77.8, per-wing targets 78.8 (adopted for the realism of the line, not the score).

Realism audit, mean of seeds 1-4, snapshots every 300 s:

| metric | before | after | after, bodies > 100 m from the map edge (before → after) |
|---|---|---|---|
| overlap | 5.87 | 23.49 | 2.05 → **0.16** |
| xcross | 1.57 | 17.15 | 0.94 → **0.05** |
| face_pct | 16.75 | 20.07 | 16.9 → 18.95 |
| rout_thru | 0.19 | 0.08 | 0.12 → 0.07 |
| drift | 0.72 | 0.92 | 0.40 → 0.78 |

- The raw overlap and xcross rise comes from one seed (seed 2: 93 pairs a snapshot), where routed Roman bodies rally stacked in the north-east map corner: the map-edge fugitive bug. Away from the edge, overlap falls by 92% and xcross by 95%.
- drift: the principes and triarii now keep station behind the hastati (the relief doctrine's support), and the engine marks a station-keeping body `Idle` while it walks with the line, so the audit counts it as sliding. It is not a realism defect.
- face_pct: legions now stand for longer with Hasdrubal's horse and loose bodies behind them, and idle bodies keep a stale facing (engine-realism agent). It is higher with the old `car_centre` target (22-30% in seeds 1-3).

Pod A/B: base `rvR_base` (f71344b, seeds 1-4): Cannae 80.7, Zama 85.1, Pydna 88.8, Pharsalus 94.4 on the old checkpoints. The run of this change (`rvR_all`) was still queued when this was written; its result is in the group report.
