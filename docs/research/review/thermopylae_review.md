# Thermopylae (480 BC, day 3): realism review

Reviewer group rvG, 2026-11-30. Scenario: `scenarios/thermopylae.json`. Keyframe derivation: `docs/research/grading/thermopylae.md` section 7.

Sources:
- **[V]** Herodotus 7.175-233 (Godley, Loeb) and Diodorus 11.4-10 (Oldfather, Loeb), read for this review.
- **[S]** Marinatos's Kolonos arrowheads and the pass-width coring, both cited from the existing notes.

## 1. Documented timeline (day 3, following Herodotus)

| # | Moment | What the sources say | Map anchor |
|---|---|---|---|
| 0 | Terrain | The way through Trachis is half a plethron wide. At Alpeni (east) and the Phoenix (west) it is a single cart-way. The Phocian wall stands across the entry (7.176 [V]). Width at the wall is about 100 m by coring [S]. | Wall x 1700. Pass 120 m wide at the wall on the map, wide part x 800-1600, West Gate narrows x ~800 (65 m). |
| 1 | Dawn | The Immortals reach the summit and the Phocians flee to the peak (7.217-218 [V]). Deserters and lookouts warn the Greeks, who hold a council and send the allies away. The Thespians stay willingly, the Thebans as hostages (7.219-222 [V]). | Phocian peak (1500,1640). Greeks behind the wall (x 1762). |
| 2 | Market hour | Xerxes attacks. Leonidas' men advance "much farther than before into the wider part of the strait". On the former days they had guarded the wall and fought in the narrow way. Persian officers drive the men on with whips; many are pushed into the sea or trampled (7.223 [V]). | Wide part x 800-1600 |
| 3 | Leonidas falls | Leonidas is killed. The Greeks drive the enemy off his body four times (7.224-225 [V]). | Wide part |
| 4 | Hydarnes arrives | The men with Ephialtes come up. The path ends at Alpenus, east of the pass (7.216, 7.225 [V]). | East Gate, x 2600-2900, then west along the road |
| 5 | Last stand | The Greeks withdraw to the narrow part, pass within the wall, and take post on the hillock at the mouth of the pass, all save the Thebans. Some Persians attack in front and throw down the wall, others stand round. The defenders are overwhelmed with missiles (7.225 [V]). The Thebans go over to the Persians (7.233 [V]). | Kolonos (1950,356) |

Diodorus (11.9-10 [V]) has a night attack on the royal pavilion instead of stage 2, and the Greeks shot down at dawn. The scenario follows Herodotus.

## 2. Before (f71344b)

![09:20 before](../../img/review/thermopylae_0920_before.png)
![10:15 before](../../img/review/thermopylae_1015_before.png)
![10:45 before](../../img/review/thermopylae_1045_before.png)

## 3. Discrepancies

| Moment | Sources | Sim (before) | Cause | Fix |
|---|---|---|---|---|
| 4 | Hydarnes comes down at Alpenus, east of the pass, behind the Greeks (7.216, 7.225 [V]) | After the trigger, the Immortals' attack (target: the Thebans) cut straight across the cliff and forest above the pass. They slid along the cliff foot at y ~500 and came down at x ~1400-1600, *west* of the wall (seed 1, 10:30) | (a) order with no route. (b) Formed bodies have no path-finding round impassable cliff | Attack `via` (2600,385) at the East Gate. Target is Leonidas' men (spartans). |
| 5 | The Thebans go over (7.233 [V]); "all save the Thebans" go to the hillock (7.225 [V]) | Thebans withdrew with the rest; `thebans_captured` failed in every seed | (a) missing order | `surrender` order to the Thebans on Hydarnes' arrival. The withdrawal goes to Spartans, Thespians and helots by name, because an order to the parent `league` overrode the Thebans' surrender. `thebans_captured` now passes 8/8. |
| 1 | Phocians on the peak (7.218 [V]) | In about half the seeds they rout under the arrows and run east along the side's retreat bearing (90). They rally hours later at x 3000-3500 and wander off the mountain. | (b) No per-command line of retreat or refuge. Their refuge was the peak, not the side's rear. | Not fixed (engine). Keyframe `th_d1_phocians` records it (closeness 0.53). |
| 1 | 1,000 Phocians (7.217 [V]) | 2 × 75 m bodies on a 50 m line, overlapping | (a) | Line 150 m |
| 2-5 | Withdraw to the hillock (7.225 [V]) | Seed 1: the Spartiates stay in "Melee" at (930,411) from 09:30 to past 11:00. Their contacts are Broken remnants of 4-40 men pinned against the cliff, and they never obey the withdrawal. | (b) Melee lock with a fleeing remnant. Withdraw is ignored while in melee. | Not fixed (engine). Repro below. |
| 5 | Last stand on the hillock, fighting to the end (7.225 [V]) | Seed 3: the Spartiates rout at 10:10 and run east, through the Immortals, toward the map edge | (b)/(c) Surrounded hoplites rout along the side's retreat bearing | Not fixed |
| 5 | Persians "attacking in front and throwing down the wall" (7.225 [V]) | The frontal divisions and archers never get past x ~800-1000. Their own fugitives pile into one point in the West Gate narrows, (820,322), and stay there for hours. Rallied bodies stand inside the pile. | (b) Fugitives jam at a single point in a defile; nobody passes | Not fixed. `th_d4_archers` fails (0.06). Repro below. |
| 3 | Leonidas falls in the sortie (7.224 [V]) | `leonidas_killed` 62% | (c) | - |
| checkpoints | The Greeks met the attack in the wide part (7.223 [V]) | `wave1_middle_gate` expected the Medes at the wall at 09:00 | research error | Removed |

## 4. Fixes made
- Hydarnes' attack is routed by the East Gate (`via` 2600,385) and aimed at the Spartiates (7.216, 7.225).
- The Thebans surrender on Hydarnes' arrival (7.233). The withdrawal to the hillock goes to the Spartiates, Thespians and helots (7.225).
- The Phocian frontage was corrected.
- 13 disposition keyframes (dawn, Phocians, sortie, Hydarnes, hillock, the frontal Persians). They replace 5 position checks.

After:
![09:20 after](../../img/review/thermopylae_0920_after.png)
![10:15 after](../../img/review/thermopylae_1015_after.png)
![10:45 after](../../img/review/thermopylae_1045_after.png)

## 5. Numbers

Fidelity, 8 local seeds:

| variant | battle fidelity | disposition closeness |
|---|---|---|
| f71344b scenario (old checkpoints) | 74.3 | - |
| old orders, new checkpoints | 76.6 | 62.1 |
| **new orders, new checkpoints** | **81.4** | **67.0** |

Keyframes that fail:

| keyframe | closeness | cause |
|---|---|---|
| th_d4_archers | 0.06 | jam in the West Gate |
| th_d4_thespians | 0.11 | routed or still in the west |
| th_d4_spartans | 0.45 | melee lock, rout |
| th_d3_hydarnes | 0.53 | column partly still on the mountain road |
| th_d1_phocians | 0.53 | rout direction |

Realism audit, mean per snapshot over seeds 1-12:

| | overlap | xcross | face_pct | rout_thru |
|---|---|---|---|---|
| before | 0.057 | 0.03 | 15.9 | 0.046 |
| after | 0.082 | 0.05 | 11.2 | 0.024 |

The whole overlap and xcross increase comes from seed 2. That seed has the West Gate pile (Persian rallied bodies inside fugitives at (820,322)) both before (overlap 0.37) and after (1.53); the pile lasts longer after because the battle runs on longer. The other 11 seeds are equal or lower after (0.01-0.06 against 0.02-0.08). This is a pre-existing engine jam, reported below, and not a scenario change.

Pod A/B: `rvG_base` against `rvG_fin` (4 seeds, my three scenarios). Not finished when this was written (shared queue). Read with `scripts/runpod/podget.sh rvG_base rvG_fin`.

## 6. Engine findings (repros)
1. **Melee lock with a fleeing remnant blocks a withdraw order.** Repro: `battlesim run scenarios/thermopylae.json --seed 1 --snap t.jsonl --snap-every 60`.
   - From 09:40 to 11:00, the Spartiate hoplites at (930,411) are in Act Melee with k = [[0,0]] contacts.
   - Their contacts are "Persian hazarabam 4" (40 → 4 men, Broken, Fleeing) and "Median hazarabam 4" (34 men, Broken).
   - The withdraw order at 09:54 is never obeyed, and the 4 men survive for over an hour.
2. **Fugitives pile into one point in a defile.** Same seed, and seed 2 from 10:10:
   - Six or more Persian bodies (Broken or rallied) sit at (820±5, 320±5) in the 65 m West Gate narrows for the rest of the battle.
   - Rallied bodies inside the pile count as friendly overlap.
   - This belongs with the "fugitives stuck" item.
3. **Shared `via` waypoint deadlock.**
   - With `via` [[2860,420],[2600,385]], five Immortal bodies froze for over an hour at (2824-2858, 411-514), each "Moving". Seed 2, 10:45 onward.
   - A waypoint must be reached within 3 m, so bodies converging on one point block each other head-on.
   - This is why the scenario now uses a single waypoint. One body sometimes still queues for minutes at it.
4. **No per-command refuge or line of retreat.** The Phocians' flight to the peak cannot be expressed. Every routed body follows the side's `retreat_bearing`.
5. **Formed bodies have no path-finding round cliff terrain.** An attack aimed across the cliff band slides along its edge.
6. The flank column arrives in `deep_mass` 50 ranks deep and 16 m wide, and fights head-on in that order. This is scenario data: it should deploy on reaching the road. I did not change it because the sources do not say how the Immortals formed.
