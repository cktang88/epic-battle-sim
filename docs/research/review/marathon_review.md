# Marathon (490 BC): realism review

Reviewer group rvG, 2026-11-30. Scenario `scenarios/marathon.json`; derivation of every keyframe in `docs/research/grading/marathon.md` section 8.

Sources: Herodotus 6.109-117, read in Godley's Loeb text (Greek and English), **[V]**. Hammond, Lazenby and Krentz are cited from the existing notes, **[S]**. **[D]** marks a design value.

## 1. Documented timeline

| # | Moment | What the sources say | Map anchor |
|---|---|---|---|
| 1 | Deployment | Callimachus the polemarch commanded the right, then the tribes in order, then the Plataeans on the left (6.111 [V]). The Greek line was as long as the Median line; the centre was "a few ranks deep", the wings strong (6.111 [V]); modern reading 4 and 8 ranks [S]. 9,000 Athenians and 1,000 Plataeans [S]. | Greek line y 2250, Persian line y 770 |
| 2 | Distance and approach | "Not less than 8 stades" between the armies (6.112 [V]) = 1,480 m. They charged "at a run" (6.112 [V]); the Persians prepared to receive them (6.112 [V]). | 1,480 m on the map |
| 3 | Contact | Whole line, 10-15 min after the start at 1.6-2.5 m/s. | Persian line |
| 4 | Long fight; wings win | "For a long time they fought" (6.113 [V]). On each wing the Athenians and Plataeans won and "suffered the routed to fly" (6.113 [V]). | Persian wings' ground |
| 5 | Centre broken | The Persians and Sacae won in the centre, "broke the Greeks, pursuing them inland" (6.113 [V]). | south of y 770 |
| 6 | Wings close | They "drew their wings together to fight those that had broken the middle", and won (6.113 [V]). | flanks of the Persian centre, inland |
| 7 | Pursuit to the ships | "Followed after the Persians in their flight, hewing them down, till they came to the sea"; fire; seven ships taken; Callimachus and Stesilaus killed there (6.113-115 [V]). | beach x > 2500, refuge (2680,950) |

Decisive action: the wings (Callimachus right, Plataeans left), then the closing on the Persian centre.

## 2. What the sim showed before the fix (seed 1-4, `marathon.json` at f71344b)

![07:20 before](../../img/review/marathon_0720_before.png)
![08:05 before](../../img/review/marathon_0805_before.png)
![09:30 before](../../img/review/marathon_0930_before.png)

## 3. Discrepancies

| Moment | Sources | Sim (before) | Cause | Fix |
|---|---|---|---|---|
| 2 | Run across the 8 stades (6.112 [V]) | Walked 1,150 m at 1.0 m/s, ran only the last 330 m; contact 07:25 | (a) orders | Advance at the sustained jog (`quick`), all-out `run` kept for the last bowshot. Contact now 07:15-07:18. A full-effort run over the whole distance was tried and lost the battle in 1 of 3 seeds through exhaustion, which no source supports. |
| 4 | Wings let the routed flee (6.113 [V]) | Callimachus' wing chased the Persian east wing into the marsh (08:10-08:30 centroid x 2000-2320, depth 650-1,050 m, facing spread 70-127°) | (a) `pursue: true` on the wings | `pursue: false` on the wing advances. |
| 5 | Centre broken and pursued inland (6.113 [V]) | Greek centre (4 deep) and Persian centre (15 deep) stand locked at y ~780 for 80 min, almost bloodless; Greek centre never gives ground | (b) push/lethality: a 4-rank hoplite line out-pushes a 15-rank Persian block (see `marathon_deepdive_report.md`) | Not fixed (engine). Checkpoint `centre_not_broken` reversed to `centre_broken` to match the text; the keyframe `mar_d3_pcentre` now records the miss (z ≈ 1.25 on position). |
| 6 | Wings close on the centre that had gone inland | Wings wheel onto the Persian centre at its start line (it never moved). Right wing often still fighting the last Persian east-wing block at x ~2050 at 08:05 | (b)/(c): follows from row 5; the right wing's taxeis also take different targets (front fragmentation, engine-realism agent) | Not fixed. `mar_d3_right` fails (closeness 0.14). |
| 7 | Pursuit to the sea and the ships (6.113-115 [V]) | No order: the army stayed at x 1400-1800 on the old Persian line; no Greek body reached the beach | (a) missing order | Script: on the Persian centre 50% routed, every Greek command attacks toward its own stretch of the beach (2580, 650-1250), `pursue: true`. Greek army centroid at 09:30 ~(2500,935). |
| checkpoints | Greek centre broken (6.113 [V]) | `centre_not_broken` passed | research error | Replaced, see row 5. |
| checkpoints | Wings close *inland* | `mar_right_closes` / `mar_left_closes` put the wings 180 m behind the Persian line; `mar_persian_centre_flees` measured routed bodies, which the centroid excludes | research error | Replaced by disposition keyframes. |
| 1 | 07:00 centroid | First history record is after the first minute, when the Greeks have moved ~70 m | (b) engine: no record at t = 0 | Deployment keyframes for the moving Greeks test facing, frontage and depth only. |
| all | 192 Athenian dead (6.117 [V]) | 3-14 Greek dead per run | (b) melee lethality against hoplites | Not fixed (engine). |
| all | Callimachus killed (6.114 [V]) | never | (b)/(c) | Not fixed. |

## 4. Fixes made (scenario data and checkpoints only)
- Advance at the jog (`quick`) instead of the walk; notes cite 6.112.
- Wings advance with `pursue: false` (6.113).
- New orders: pursuit to the ships after the Persian centre breaks (6.113-115), each command to its own stretch of the shore.
- 13 disposition keyframes (deployment, contact, wings, centre, convergence, sea), replacing four position checks and one zone check. `centre_not_broken` reversed to `centre_broken`. The `centre_contact` window moved to 07:08-07:25 for the run.
- Scenario description updated to the verified sequence.

After:
![07:20 after](../../img/review/marathon_0720_after.png)
![08:05 after](../../img/review/marathon_0805_after.png)
![09:30 after](../../img/review/marathon_0930_after.png)

## 5. Numbers

Fidelity, 8 local seeds:

| variant | battle fidelity | disposition closeness |
|---|---|---|
| f71344b scenario (old checkpoints) | 70.9 | - |
| old orders, new checkpoints | 69.7 | 61.9 |
| **new orders, new checkpoints** | **77.1** | **90.8** |

Per-keyframe closeness (8 seeds), new scenario: every deployment, contact, wing and sea keyframe scores 1.00. Two fail: `mar_d3_left` 0.66 and `mar_d3_right` 0.14. `mar_d3_pcentre` passes at 1.00 only because its facing term dilutes the RMS; the position term alone is 1.24σ off, because the Persian centre never advances.

Realism audit (seeds 1-6, mean per snapshot, every 60 s):

| | overlap | xcross | face_pct | rout_thru | drift |
|---|---|---|---|---|---|
| before | 0.28 | 0 | 30.7 | 0.12 | 0.05 |
| after | 0.20 | 0 | 31.0 | 0.12 | 0.01 |

face_pct is within seed noise.

Pod A/B: `rvG_base` (f71344b) against `rvG_fin` (this diff), 4 seeds, scenario subset (marathon, thermopylae, leuctra). Both jobs were queued behind about 40 other jobs on the shared pod and had not finished when this was written. Read them with `scripts/runpod/podget.sh rvG_base rvG_fin`.

## 6. Engine findings (for central handling)
1. **Thin centre is never broken** (row 5). Repro: `battlesim run scenarios/marathon.json --seed 1 --snap m.jsonl --snap-every 60`. athens_centre (2 × 900 men, 4 ranks) against persian_centre (8 × 1,000, 15 ranks, quality 0.62) stays at y 780-784 from 07:18 to 08:40, with under 10 casualties a side. Persian melee lethality is 0.0013 per engaged man-minute.
2. **No history record at t = 0**: `World::record` first runs after the first minute, so a disposition at the start time measures bodies that are already moving.
3. **Wing front fragments after victory**: the 4 right-wing taxeis turn to different targets (facing spread 58-150° at 08:05). This is the engine-realism agent's "front fragmenting" item.
