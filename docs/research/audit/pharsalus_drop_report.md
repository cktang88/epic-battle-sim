# Pharsalus drop 84.3 -> 74.5 (fidelity_log, 82e7aaa -> 986a20a, 4 seeds)

## 1. Bisect (HEAD 3c06952, Pharsalus alone, `BSIM_TUNE` one switch off)

Seeds 1-2: every candidate off gives 72.1 (no change) except `lat_lean_k` 0 (73.4), `foot_pursuit_k` 0
(78.3) and `slope_phys_k` 0 (84.8). Seeds 1-4: default 72.1 (Caesar 2, Pompey 2), `slope_phys_k` 0 83.2 (Caesar 4).
So at seeds 1-4 the move is `slope_phys_k`.

## 2. The switch is not the cause

- Pharsalus' ground is a 0.3% tilt (`heights: tilt grade 0.003`) and nothing else. `slope_phys_k` 1 turns the old
  blow and shove factor 1 + 2 dz/dist (about 1 +/- 0.006 here) into a shove factor of 1 + (65 kg + load) g sin(theta) / 457 N
  (about 1 +/- 0.006) and blows at 1. The change is under 1% on every melee.
- On the same map with the tilt set to 0, the switch on and off are byte-identical (82.0, Caesar 3 Pompey 1).
- More seeds, on / off:

| seeds | on: winners, score | off: winners, score |
|---|---|---|
| 1-4 | Cae 2 Pom 2, 72.1 | Cae 4, 83.2 |
| 5-12 | Cae 7 Pom 1, 81.2 | Cae 7 Pom 1, 80.7 |
| 13-24 | Cae 10 Pom 2, 78.8 | Cae 6 Pom 6, 74.6 |
| 1-24 | Pom 5 | Pom 7 |

Pharsalus has two outcomes. In 20-30% of seeds Pompey wins, with or without the switch. A perturbation under 1%
moves which seeds those are. The 84.3 -> 74.5 move is a 4-seed sample of that split. `slope_phys_k` is correct and
stays on.

## 3. What the battle leans on (seed 1 trace)

Seeds 1-8 at defaults, Caesar's win against Pompey's:

| | Pompey wins (s1, s4, s7) | Caesar wins (s2, s3, s5, s6, s8) |
|---|---|---|
| Pompeian horse broken before 09:00 | 5 | 8-13 |
| fourth-line cohorts broken before 08:00 | 2-5 | 0-2 |
| Pompey leaves the field | 09:31-09:40 | 07:30-08:25 |

In both outcomes the infantry line fight is about even: seed 1, 07:10-08:00, Caesarian foot lost 573 and Pompeian
foot 553 (BSIM_DEBUG_MTERMS). With half the men, Caesar's first line then routs cohort by cohort (8-12 before 08:30),
whoever wins. Caesar wins only if the six cohorts rout Labienus' horse. That matches the sources' account (BC 3.93-94:
the cohorts routed the horse and turned the left, then the third line finished it). The fault is that this fight is a
coin flip.

Why the six cohorts lose it at seed 1: Caesar's own horse (Gallic and German horse 3, 62 m front), giving ground as
the scenario's rout, runs into cohorts 5 and 6 of the fourth line (29 m x 31 m) at 07:15. The router-pass rule
(`router_pass_k`, old share) holds each cohort's cohesion at 1 - share with share 0.60. That share is lane f =
min(1, 62/29) = 1, times penetration over depth. The ground the horse actually covers is 0.25 of the cohort's box
(BSIM_DEBUG_ROUTPASS: `share old 0.604 area 0.248`). Cohort 5 drops from 0.88 to 0.40 cohesion in one tick. Cohort 6
does the same. Their steadiness against the Pompeian charge falls to about 0.5 (p_break 0.08-0.29 a charge), and
cohort 6 breaks before Pompeian horse 5 at 07:22. Then the horse is not routed, Pompey does not leave, and the even
line fight decides it.

Sources: fugitives disorder the files they stand among (Xen. Hell. 6.4.13; Froissart on Crecy), and fugitives in the
intervals cost nothing (Livy 8.8.9-12). Caesar's horse only "gave ground a little" (BC 3.93.3), and the cohorts at once
"rushed forward" in good order and routed the horse (BC 3.93.5; Plut. Pomp. 71.4; Caes. 45.2). The old share
counts the whole lane as disordered when a wide router is a few metres into a narrow body. `router_geo_k` 1
(already built and sourced: the share is the overlap area over the body's box) fixes that generally.

## 4. Fix
`router_geo_k` 1, Pharsalus seeds 1-8: Pompey wins 1 (defaults: 3; seeds 1, 4, 7), score 80.1 (level 2: 79.6).

15 x 2 smoke on 3c06952 with BSIM_EVAL_INV=1, defaults against `router_geo_k` 1 (score is information):

| | agin | aust | cann | cowp | cyno | gaug | hast | hyda | leuc | mara | phar | pydn | ther | wate | zama | mean |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| default | 67.4 | 57.1 | 70.6 | 66.5 | 79.8 | 69.8 | 64.5 | 68.2 | 66.4 | 84.6 | 72.1 | 77.2 | 76.0 | 66.7 | 68.6 | 70.37 |
| geo 1 | 69.1 | 60.1 | 69.9 | 67.0 | 71.5 | 76.4 | 61.2 | 63.6 | 65.9 | 80.3 | 78.7 | 74.8 | 80.5 | 70.3 | 68.6 | 70.53 |

Invariants (`INV` lines):
- Defaults: 2 of 30 runs violate (Cynoscephalae s2 friend_ovl 1 and friend_xcross 1; Waterloo s1 fug_in 5). These
  are on main already, not this change.
- `router_geo_k` 1: 1 of 30 (Waterloo s2 enemy_in 1, onset "turn"). This one is new with the switch.

**Not flipped.** The brief requires 0 violations. `router_geo_k` is also the C2 workstream's switch (WORKSTREAMS.md
row C2), held off earlier over Agincourt (-3.3, French win 4 of 8 with `lead_size_k`) and Leuctra (-5.2) at 24 seeds.
Under the adoption rule it should go on once:
1. Waterloo s2's turn into an enemy is traced (one pair-minute);
2. Cynoscephalae (-8.3) and Hydaspes (-4.6) at 2 seeds are checked at 8 seeds and traced if they hold.

That is C2's item. This report gives it the Pharsalus case: the old share over-counts a wide router in a narrow
body (0.60 against 0.25 measured).

## 5. Open (not this item)

- The infantry line fight is about even, so Caesar's first line routs 8-12 cohorts before 08:30 in every seed, and
  Caesarian dead are about 3,100 at the median against the sources' 200-1,200 (BC 3.99; Appian BC 2.82). Caesar's
  veterans hit at q 1.12 against Pompey's 1.02, roughly a 10% edge on half the men. What should make the line hold
  is unowned.
- The scenario's stand-in for Caesar's horse "giving ground a little" (BC 3.93.3) is a rout (checkpoint
  cae_cav_gives_ground: 30% routing). That sends the horse through its own fourth line as fugitives. A drilled
  withdrawal through the intervals (Livy 8.8.9-12) would cost the cohorts nothing.

## 6. Follow-up (2026-12-11): invariants cleared, `router_geo_k` on

- **Defaults.** Cynoscephalae s2 and Waterloo s1 no longer violate on 8d73f84 (`battlesim inv`, and the eval's
  `INV` lines at seeds 1-4). Something merged since 3c06952 cleared them; not traced further.
- **Waterloo s2 with `router_geo_k` 1.** enemy_in 46 between 42nd Black Watch and 25e & 45e Ligne (column) at
  t 18272, onset "+turn". The empty cause name was `Lattice`, which was missing from `CAUSES` and is now labelled.
  The column, 76.6 m wide, countermarched 163.7 -> -44.6 deg in one tick: face_k's countermarch sets the new
  front at once with no room check. Its box swung 8.3 m into the 42nd. Fix: `cmarch_room_k` 1. Where the
  turned box would enter a formed body (`turn_room`), the files reverse exactly: front + 180 deg on the same
  ground (Asclepiodotus 10). The rest of the turn is the ordinary wheel, which is room-checked. Result:
  enemy_in 0.
- **Smoke** (15 x seeds 1-4, BSIM_EVAL_INV=1). Invariants are 0/60 in all three configs.

| | agin | aust | cann | cowp | cyno | gaug | hast | hyda | leuc | mara | phar | pydn | ther | wate | zama | mean |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| cmarch 0 | 83.0 | 71.5 | 77.7 | 76.7 | 74.2 | 83.8 | 65.3 | 74.1 | 66.2 | 86.0 | 83.4 | 82.5 | 86.9 | 75.9 | 70.8 | 77.2 |
| cmarch 1 | 83.0 | 71.6 | 77.7 | 76.7 | 74.8 | 83.4 | 65.3 | 74.1 | 66.2 | 86.0 | 83.4 | 82.5 | 86.9 | 76.3 | 71.2 | 77.3 |
| + geo 1 | 72.2 | 70.4 | 78.7 | 77.7 | 76.8 | 84.0 | 67.5 | 72.1 | 69.6 | 85.0 | 83.5 | 81.6 | 86.9 | 77.5 | 71.2 | 77.0 |

`router_geo_k` is now 1 by default.

**Open:** Agincourt -10.8 at 4 seeds. This is the C2 concern from before: under the old share the French win
more often. Under the adoption rule it is to be traced at 8 seeds, as the next item.

**Agincourt follow-up (2026-12-11):** the drop was French fugitives no longer disordering the following French
battles. They stand held at the battles' corners, and level 1 charges only that ground. `router_geo_k` 2 now sweeps
the router's motion relative to the friend, so a body walking into its own fugitives is charged too, and level 2
is the default. Agincourt 8 seeds 75.7 -> 79.8; see agincourt_geo_report.md.

## 7. The later 83.6 → 79.4 entry (89a99a5 → 08b5798, seeds 1–4)

**Seed 2 changes winner in a controlled comparison.** On the clean `492e49d` binary (same engine
and scenarios as `08b5798`), restoring the earlier switch values gives Caesar a win. At defaults
Pompey wins. On the common rubric the seed 2 difference contributes −6.08 points to a four-seed mean.
The earlier settings are a proxy for `89a99a5` since the binary retains the later rally-hold and
defile fixes. Section 2's 24-seed slope experiment concerned different revisions.

| Seed 2 | Earlier switches | Later defaults |
|---|---:|---:|
| Fidelity with the old checks | 82.080 | 59.318 |
| Fidelity with the later checks | 83.361 | 59.045 |
| Fourth line receives the order to charge | 07:14:34 | 07:14:34 |
| Half the fourth line routed | never | 07:45 |
| Half Pompey's horse routed | 07:30 | 10:00 |
| Fourth line receives the order to turn the left | 07:30:04 | 10:00:14 |
| Caesar's centre third line receives the attack order | 07:30:10 | 10:01:58 |
| Army break | Pompey 08:06 | Caesar 09:21:30 |

The order to turn the left and the signal to commit the third line depend on the cavalry rout
(BC 3.93–94, `scenarios/pharsalus.json`). At defaults both arrive after Caesar's army has broken.
Objectives cost 12.05 more points in seed 2, events 6.80 and losses 3.49. The physical invariants
were clear in both runs. At the later defaults seeds 3 and 4 were Caesarian victories, scoring 82.85
and 88.84 with the later checks.

**Isolated comparison.** On the same binary, changing only `router_geo_k` from 2 to 1 for
`run scenarios/pharsalus.json --seed 2 --until 07:50 --inv` preserves the initial crossing.
Gallic and German horse 1 runs into fourth-line cohort 2 at t = 884 s. The seven recorded
overlap shares match from t = 884 to 896, peaking at 0.357. At level 1 the occupied area limits
cohesion. Level 2 also subtracts the ground newly swept each tick. At t = 896 cohort 2 has
0.65 cohesion at level 1 and 0.08 at level 2. At level 1 Pompey's horse reaches 50% routed by
07:42, the third-line centre receives its order at 07:41:50, and the fourth line holds through
the cutoff. The order log uses seconds and the rout checkpoint samples minutes. This isolates an
effect on the cavalry fight. The short run gives no final winner.

**Combined movement changes.** A full seed 2 replay on the release build through `e29be75`
(SHA-256 prefix `4851a0e577bd`) scored **86.142** with the current checks. Caesar won and all
10,800 ticks passed invariants. The first crossing of the fourth line by horse 1 was now through
cohort 1 at t = 932. Cohort 2 had full cohesion at 07:15. Pompey's horse reached 50% routed at
07:32, the fourth line held, Pompey left at 07:49, the fourth line reached the left flank or
rear at 08:11, and the Pompeian army broke at 08:39. The path to the cohorts already differed,
so this result covers the combined changes. The separate [sweep test](../../../crates/sim/tests/router_sweep.rs)
checks that both bodies' current steps enter the calculation in either processing order.

**Reproduction.** Use `git show 89a99a5:scenarios/pharsalus.json` as the input for both
`eval --seed0 1 --runs 1 --json` calls on `492e49d`, with `BSIM_EVAL_RUNS=1`, `BSIM_EVAL_INV=1`,
`BSIM_DEBUG_ROUTPASS=1` and `BSIM_ORDLOG=1`. Leave `BSIM_TUNE` unset for defaults. The earlier
switches are

```json
{"strike_room_k":0,"router_geo_k":1,"sup_pass_k":0,"turn_commit_k":0,"obj_next_k":0,"skirm_retire_k":0,"wedge_depth_k":0,"flee_clear_k":0,"map_edge_k":0}
```

The only scenario change was removal of the inferred `ph0930_pom_c2` check (`623393e`). To rescore
the same trajectory, let D be the old disposition closeness and C the removed check's closeness,
both on 0–1. Add `100 × (3/16) × (D − C)/10` to the old fidelity. All eleven dispositions had
equal weight and ten remain. In seed 2 the change adds 1.28 points to the earlier settings and
subtracts 0.27 from defaults.

**Open.** Repeat on exact historical builds with matched seeds 1–4, then check 5–8 before
inferring how often the outcome changes. The available runs establish a mechanism in seed 2 and
leave the exact four-seed attribution open.
