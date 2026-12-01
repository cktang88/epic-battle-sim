# Waterloo realism review (18 June 1815)

Reviewer group rvN, 2026-12-01. Scenario `scenarios/waterloo.json`; keyframe derivation in `docs/research/grading/waterloo.md` section 8.
Tags: [V] read in the source text; [S] secondary source read this session (Wikipedia, *Battle of Waterloo*, read in full; it follows Siborne, Adkin, Hamilton-Williams, Barbero and Hofschroer); [U] unverified. The standard works themselves were not reachable.

## 1. Documented timeline
| Time | What the sources say | Source |
|---|---|---|
| 11:00 | Wellington's infantry "in a line just behind the crest" of the Mont-St-Jean ridge along the Ohain road, on the reverse slope, over about 4 km. Hougoumont anchors the right, Papelotte the left; La Haye Sainte, held by 400 KGL light infantry, stands in front of the centre. The French are on the La Belle Alliance ridge ~1.3-1.4 km south: Reille west of the Charleroi road, d'Erlon east of it, Lobau and the Guard behind. | Wikipedia [S] |
| 11:30-13:00 | Reille's attack on Hougoumont; the Grand Battery opens. Prussian columns seen near Chapelle-Saint-Lambert at ~13:15. | Wikipedia [S] |
| ~13:30 | "A little after 13:00, I Corps' attack began in large columns": Donzelot, Marcognet and Durutte each one deep column of 8-9 battalions with a front of 160-200 files, echeloned from the left ~400 paces apart, "advancing at about 13:30 over a front of about 1,000 m". Quiot's brigades go against La Haye Sainte. Picton's division meets them at the hedge with a volley and the bayonet. | Wikipedia [S] |
| ~14:00-14:30 | The Household and Union Brigades charge downhill, rout the cuirassiers and the columns, take the 45e and 105e eagles, ride on to the Grand Battery and are counter-attacked by lancers and cuirassiers. | Wikipedia [S] |
| 16:00-17:30 | "A little before 16:00" Ney sends Milhaud's cuirassiers and the Guard light cavalry (~4,800 sabres) against the squares in the ~950 m between Hougoumont and La Haye Sainte; Kellermann and Guyot follow (67 squadrons). | Wikipedia [S] |
| 16:30-20:00 | Bulow from the Bois de Paris ("the way to Plancenoit was open" at 16:30); Lobau driven from Frichermont; the Young Guard to Plancenoit, which changes hands five times; La Haye Sainte falls ~18:00; Zieten reaches Wellington's left ~18:00-19:00. | Wikipedia [S] |
| ~19:30-20:00 | Five Middle Guard battalions in battalion squares, led by Ney obliquely against the centre-right, are stopped by Maitland's Guards, Halkett, Chasse and the 52nd; general advance. | Wikipedia [S] |

## 2. Discrepancies
| Moment | Sources | Sim (seed 1, before) | Cause | Fix |
|---|---|---|---|---|
| 12:04 onward | D'Erlon's attack was ordered by Napoleon for ~13:00-13:30; Milhaud's cuirassiers stayed back until ~16:00 | "Marshal Michel Ney attacks 2nd Light Bn KGL (La Haye Sainte) on own initiative" at 12:04. That initiative order goes to the whole left wing: d'Erlon's columns leave at ~12:15, hit the ridge at 12:40 and are broken by 13:00. Milhaud's cuirassiers charge at 12:30 and are spent by 16:00 (wathier 1,400 men down to ~430). `dp_donzelot_ridge`, `dp_marcognet_ridge` and `dp_quiot_lhs` fail at z 5-13. | (b) engine: `leader_ai` "planned" checks only script entries addressed to the leader's own command or its parents. Ney's divisions all have orders still to come, but Ney himself has none, so the wing commander attacks on a whim. | Reported, with a patch (section 5) |
| d'Erlon's bearings | Each division one column on one axis, straight up the slope | Bodies veer west toward La Haye Sainte, the named target of Ney's initiative order (donzelot centroid x 3125-3712 at 13:55, facing 25-50) | (b), follows from the above. The rest of the "scattered bearings" in the README shot is the per-body target choice the engine agent owns. | Reported |
| Picton, Union Brigade | Picton charges at the hedge; the Union charges ~14:00 | Kempt and Pack never charge, and the Union and Household brigades stand idle at their start in 2 of 4 seeds, because their triggers need Picton engaged and d'Erlon broke by fire 150 m short | (b), follows from the above | Reported. With the patch below the sequence runs (Union charging at 14:30) |
| 14:50-17:20, the 19e & 51e (README close-up) | D'Erlon's corps rallies on its starting ridge | One corps-level rally order with `deploy: line, gap: 40` strings the 16 bodies, now in line3 (265 m each), over ~5 km. The 19e & 51e slides 3.6 km west, "Idle" and facing west (-102), and stands beyond Hougoumont at 17:00. | (a) order data, plus (b): an idle body sliding to a far slot reads as drift | Per-division rally orders on each division's own ground in column (`deploy: column`). Seed 1 after: the 19e & 51e stands at (4618,3298) in column facing north at 17:00 |
| Rallied d'Erlon bodies | Re-formed facing the enemy | Idle bodies keep their last facing (e.g. 316 deg on many bodies at 15:30 before; marcognet 117 deg after) | (b) engine: stale facing (engine agent's item) | Reported |
| Middle Guard | Mounted ~19:30, at the crest ~19:45-20:00 | Ordered 19:05; at 19:30 it is ~600 m short of the crest at 0.77 m/s, which is the pas ordinaire | (c): the keyframe was moved to 19:50, with the arithmetic in the desc | none |
| Deployment, distances, frontages | as above | Allied line 65-100 m behind the crest, 3.9 km front; ridges 1.43 km apart; La Haye Sainte 240 m out; d'Erlon divisions 330 m apart (400 paces ≈ 260-300 m) | (c) matches within the sds | none |

## 3. Fixes (scenario)
- The 14:50 I Corps rally: one corps order replaced by four division orders (Quiot 4290, Donzelot 4620, Marcognet 4950, Durutte 5450, all at y 3150, in column, facing north), with source note.
- `derlon_mid_slope`, `union_charge_valley` and `milhaud_front_squares` replaced by 20 disposition keyframes.

## 4. Evidence
| | 13:55 | 17:00 (README close-up area) |
|---|---|---|
| before | ![](../../img/review/waterloo_1355_before.png) | ![](../../img/review/waterloo_1700_before.png) |
| after | ![](../../img/review/waterloo_1355_after.png) | ![](../../img/review/waterloo_1700_after.png) |

At 17:00 after: the rallied I Corps stands on its own ridge in front of the Grand Battery. Before: Donzelot's division is strung out westward toward Hougoumont. At 13:55, both versions show d'Erlon already broken; that is the engine item, not changed here. Also committed: `waterloo_1950_*`.

Realism audit (mean per snapshot, 4 seeds, snaps every 60 s), before then after: overlap 1.88 / 1.79, xcross 0.24 / 0.21, face_pct 23.7 / 24.0, rout_thru 0.30 / 0.25, drift 1.32 / 1.28. face_pct is +0.3, inside seed noise; the rest are better.

Fidelity, with the same keyframes on both versions (local, 8 seeds): 73.7 before, 72.7 after. That is within the ±5 noise at 8 seeds. The fix only changes the field after 14:50, and the 13:55 keyframes fail on the engine item below in both versions. The pod A/B (`rvN_aw_s4`) was still queued behind other jobs when this was written.

## 5. Engine item: wing commanders attack before their divisions' planned orders (repro and patch)
Repro: `battlesim run scenarios/waterloo.json --seed 1 --snap s.jsonl --snap-every 300`; events: `12:04 [initiative] Marshal Michel Ney attacks 2nd Light Bn KGL (La Haye Sainte) on own initiative`. Then `battlesim timeline ... --trace "19e & 51e Ligne (column)" --every 600` shows Hold/Idle until 12:10, Attack/Moving at 12:20 and Charging at 12:40, although no order reaches Donzelot before 13:04.

Cause: `Sim::leader_ai` (crates/sim/src/command.rs) treats a leader as "planned", and so waiting, only if a script entry is addressed to his command or one of its parents. Ney (`ney`, a wing) has none of his own, although every division under him does.

Proposed fix, tested locally behind the switch: with `plan_waits >= 2`, a script entry addressed to any descendant also makes the leader wait. Seed 1 with `BSIM_TUNE='{"plan_waits":2}'`: no Ney initiative until 19:19. D'Erlon reaches the ridge at 13:30-13:45 in columns facing 343-350 deg. Milhaud stays intact (1,400 and 1,480 men) until it is ordered forward. Kempt and Pack go into squares, and the Union Brigade charges at ~14:30. The patch is about 25 lines; it is held for the engine agent because it applies to every scenario that has wing-level leaders.
