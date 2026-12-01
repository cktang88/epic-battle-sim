# Scoring report: score fixes from the scoring bug hunt (build D)

Source: the scoring bug hunt (findings 2-10; finding 1, the podab thresholds, landed separately in 6ae1d17).
Pod, seeds 1-4, the 15 real battles, same engine as before (no sim change).

## What changed
1. **Typos fail to load.** A checkpoint naming an unknown command, side or zone, a malformed clock, an unknown
   `count`, `mode` or face, or a field the format does not know, now fails `World::new` / `Scenario::parse`
   (CLI, WASM). They used to score silently against command 0, side 0 or t = 0, or drop a window. All 15 battles
   and the micro tests load.
2. **First contact every tick** (`contact` checks): recorded on the tick it happens, not only when still going on
   at a minute sample. The `engagement` keyframes were already per tick.
3. **Smooth disposition scoring:** exp(-z^2/2) at every z, as documented; the old code scored 1 up to z = 1
   and then dropped to 0.61.
4. **Dead-only figures count the dead.** `loss_ratio` takes `count` like `losses`; 27 checks in 10 battles whose
   source figure is of the dead now use `"count": "killed"` (Agincourt ratio; Cannae car_losses, ratio;
   Cynoscephalae rom_losses, ratio; Hastings nm_losses, en_losses, ratio; Hydaspes mac_losses, ratio; Leuctra
   spartan_losses, lacedaemonian_losses, spartiate_losses, boeotian_losses, boeotian_losses_floor, ratio,
   allies_light; Marathon greek_losses, greek_losses_floor, ratio; Pydna rom_losses; Thermopylae greek_total,
   persian_total, ratio; Zama car_dead, rom_losses, ratio).
5. **Aspect weight scales with its evidence:** weight x min(1, E / 6), E = sum of the grade weights (A 3, B 2,
   C 1) of the aspect's checks. A lone check no longer carries a whole aspect: Thermopylae `leonidas_killed` goes
   from 23% of the battle's score to 9%, Gaugamela's leader checks from 25% to 7%, Marathon's grade-C
   `callimachus` and Waterloo's `picton_killed` to 2%, Waterloo's lone `position` check from 14% to 6%. Chosen over folding leader fates into `event` because events' many timed checks would then
   swamp a death the sources treat as decisive; README, Fidelity.
6. **`setup` aspect, weight 0** (reported, not scored): 89 disposition keyframes that test the scenario file or
   the script, not the sim. Rule (`scripts/analysis/setup_keyframes.py`; documented here and in each grading doc):
   - deployment: `at` within 5 min of the start, or before the command's first sourced contact, within 100 m of
     its starting centroid and never more than 0.25 sigma off in the bug hunt's 8 seeds;
   - scripted destination: before the command's first sourced contact (engagement keyframes and contact checks
     naming it or a command above or below it), within 100 m of a script or initial target of such a command
     issued by then, and never more than 0.25 sigma off in the 8 seeds (march timing did not bind).
   Keyframes at scripted points the sim could miss (a march to arrive in time, ground held under attack) stay.
   Per battle: Agincourt 6, Austerlitz 2, Cannae 10, Cowpens 4, Cynoscephalae 5, Gaugamela 7, Hastings 7,
   Hydaspes 4, Leuctra 4, Marathon 3, Pharsalus 9, Pydna 7, Thermopylae 3, Waterloo 5, Zama 13; the ids and the
   reason for each are listed at the end of each `docs/research/grading/<battle>.md`.
7. **Weights consistent and documented.** README now gives the grade weights, the evidence scaling, and how the
   battle gradings set the minor aspects (objective 3 in all 15, so it counts as much as dispositions and
   contacts). The `position` weight was removed from the 11 gradings with no position check (it applied to
   nothing; positional uncertainty is in the keyframes' sds).
8. **Data errors.**
   - Waterloo `dp_household_charge` 14:15 -> 14:30: the sources give only 14:00-15:00 (Brown [S]); the
     contact keyframes `k_heavies` (14:15, sd 20) and `k_counter_charge` (14:35) follow the window.
   - Waterloo `lhs_holds_midday` scores Baring's garrison not breaking before 17:15 instead of the zone majority,
     which passes to Quiot's brigades as soon as they surround the farm (as they did at ~13:30) while the
     garrison still holds.
   - A disposition keyframe whose command has only fugitives left is scored on where they are (`pos` only)
     instead of err 4: Hydaspes `hyd_d0915_mac_coenus`, Leuctra `lc_d4_spartans`, Cynoscephalae
     `cyn_d1015_tribune` now measure real misses (1-3 km at seed 1). Zama `zd0900_car_vets` stays a full miss
     where the veterans are gone entirely (the sim's veterans engage at 07:43 and are destroyed early).
   - Hydaspes elephant front 4,350 sd 1,750 (the middle of the sources' 2.6-6.1 km, not Curtius alone).
   - Hastings `disp_royal_*`: the wing-frontage sentence copied into the housecarls' desc is corrected; no
     source gives their frontage, so no `front` component is added.

## Numbers (pod, seeds 1-4, 15 real battles; same engine)

Suite mean fidelity **73.3 before, 69.8 after**. Attribution, recomputed from the same runs:
- items 2-4 and 8 (per-tick contact, smooth dispositions, dead-only counts, data fixes): 73.3 -> 72.3;
- item 5, evidence-scaled aspect weights: -> 72.6;
- item 6, setup keyframes unscored: -> 69.8 (they scored 98% on average and never varied).

Share of the score from checks that never vary across the 4 seeds ("const"): 47% with the setup keyframes scored,
42% without (4 seeds overstate it; the bug hunt measured ~40% at 8 seeds before any fix). The rest of the constant
share is checks the sim always passes for real reasons (winners, army breaks in their windows, contacts at the
right hour), not file tests.

```
battle: before = main a222c85; A:all = items 2-4, 8; B:+scale = item 5; after = item 6 as well
battle         before |  A:all B:+scale  after | const0  const
agincourt        83.5 |   82.8   83.1   81.3 |     50     43
austerlitz       76.0 |   73.9   73.9   73.1 |     44     42
cannae           72.2 |   70.6   70.6   67.2 |     49     44
cowpens          79.1 |   77.6   77.6   73.7 |     59     53
cynoscephalae    69.8 |   68.8   68.4   65.1 |     39     36
gaugamela        76.3 |   75.4   73.8   70.6 |     37     35
hastings         62.2 |   60.7   59.9   57.0 |     57     55
hydaspes         65.6 |   65.3   65.1   62.0 |     33     27
leuctra          68.8 |   67.4   67.7   65.0 |     29     24
marathon         77.0 |   75.0   80.1   79.3 |     62     54
pharsalus        74.8 |   74.4   74.4   72.8 |     28     19
pydna            86.6 |   86.5   84.1   81.9 |     63     48
thermopylae      71.1 |   70.4   72.9   71.1 |     41     41
waterloo         66.4 |   67.5   70.4   67.1 |     50     46
zama             69.7 |   68.6   67.2   60.2 |     66     58
MEAN             73.3 |   72.3   72.6   69.8 |     47     42
```

JB final bundle against the defaults, summed over the 15 battles (same binary, seeds 1-4): -10.7 under the new
score, -13.8 without the contact and physical aspects; the regenerated
`docs/research/audit/fidelity_breakdown.md` has the per-battle table.
