# Marathon root-cause analysis: report

Patch: `/tmp/claude-0/marathon_fix.diff` (against 897ffd7). Every change sits behind a new `Tuning` field. With the defaults the behaviour is the same as before: the 16-run baseline after the patch matches the 16-run baseline before it.

## Root causes found (seed 1/3 snapshots + BSIM_DEBUG_*)

1. **The Greeks were killed by point-blank archery, not by melee.** In the baseline, Greek losses were *fire 753, melee 21*. Persian blocks shot in every bout lull (an 8 m step-back) and whenever they stood unengaged 2-10 m from a taxis. Per block, about 95% of the hits came at gaps under 15 m. The Greeks could not reply, so they also took `m_unanswered` drain.
2. **The push contest was mis-scaled in two ways.**
   - `push_share_k=1` counts frontage twice: each Greek taxis's pressure (265) is multiplied by its 0.53 share, so it reads 140 against the Persian block's 156.
   - `push_sum_k` compares the pressure **received** by body a with the pressure received by body b. A 101 m taxis facing two 54 m blocks receives from both, while each block receives only from its own part of the taxis. The wide body therefore loses the shove even when it is heavier per metre. This is why `push_share_k=0` alone made things worse.
3. **Recovery cancels the push drain inside the melee.** A beaten Persian block (s=+0.33) took push drain of 0.031/min. Leader aura (0.016) plus support (0.012) gave back 0.028/min, even mid-bout, and the full `m_recover` applied in the lull. The block sat at its morale cap of 0.83 and cohesion 1.0 for hours. A 1-v-1 test misses this because its bouts are continuous.
4. **The lines came apart, and the gaps produced the flank drain that broke the Greeks.** At close quarters `advance_goal` sets the goal to the enemy body's centre, so a taxis slid 40-90 m sideways after a narrow block. Holding Persian blocks re-wheeled every perception tick toward the nearest enemy's centre, up to 70° off their front (the check ratchets on `goal_facing`). Unengaged blocks then stood 10 m off a Greek flank, which gave `m_flank` of 0.075-0.136/min until the taxis routed. This was 54-87% of Greek rout drain.

## New switches (default 0 = old behaviour)

| field | mechanism | source / reasoning |
|---|---|---|
| `close_fire_m` (15) | foot cannot loose bows or slings (range > 60 m) at a formed enemy facing it within this gap; javelins and pila are unaffected | Hdt 9.62: the Persians "dropped their bows" once the Spartans closed. Shield and spear need both hands within a lunge. |
| `push_bal_k` (1) | each body's balance is total pressure received against total given (no share discount); a single pair reduces exactly to the pair contest | consistency of the force balance; Polybius 3.113-115 (several bodies on one front still add up) |
| `contact_rec_k` (1/2/3) | no morale recovery face to face (contact, lull, or within 2×`bout_step_m`). 2 = only for a body driven back in the last 3×`bout_lull_s`. 3 = recovery offsets fear terms but never loss or push blows | Sabin JRS 2000 p.15 (accumulated loss and fatigue); du Picq (a withdrawal that lasts brings terror) |
| `close_dress_k` (1) | at close quarters, close straight ahead on an enemy already before our frontage; no sideways slide | line_dressing.md; Asclepiodotus xii.11 |
| `hold_wheel_k` (1) | a holding body does not wheel while in contact or a lull, or toward an enemy already before its frontage | "a formed line wheels only at the halt, not in the press" (existing rule, now applied to Hold) |
| `bout_shock_k` | morale blow to the loser of each bout | Thuc. 4.96. **Do not enable**: −10 over the suite (Cannae −12) |

## Fidelity (BATTLE FIDELITY %, 16 runs)

C1 = `close_fire_m 15, close_dress_k 1, hold_wheel_k 1`. C2 = C1 + `push_bal_k 1, contact_rec_k 2`. C3 = C1 + `push_bal_k 1, contact_rec_k 3`.

| battle | base | C1 | C2 | C3 |
|---|---|---|---|---|
| marathon | 38.3 | 36.3 | **70.4** | 67.1 |
| cannae | 65.4 | 63.1 | 71.8 | 71.8 |
| pharsalus | 57.0 | **71.2** | 54.7 | 54.9 |
| leuctra | 52.9 | 56.8 | 50.7 | 49.6 |
| hastings | 64.8 | 66.0 | 73.9 | 75.5 |
| zama | 86.2 | 85.2 | 82.7 | 82.5 |
| pydna | 85.0 | 87.9 | 73.6 | 71.6 |
| cynoscephalae | 80.3 | 76.3 | 73.8 | 80.6 |
| **sum** | 529.9 | 542.8 | 551.6 | **553.6** |

8-run single switches, as change in summed score over the 8 battles: `close_fire_m` +3, `contact_rec_k=1` alone −5 (Marathon is unchanged without `push_bal`), `push_bal_k` alone −22 (Pydna −14, Hastings), `close_dress+hold_wheel` +16, `bout_shock_k=0.1` −10. 8-run noise is up to about 13 points on bimodal battles, so the 8-run single-switch numbers are indicative only.

Marathon at C1 + `push_bal_k` + `contact_rec_k=1` + `bout_shock_k=0.1` (16 runs): 68.6%. The Greeks win 15 of 16. The Persian wings rout at about 07:45-07:50 and the centre at about 08:00. Persian losses are about 24%, Greek losses 0.5%.

## Recommendation

- **Turn on now:** `close_fire_m=15`, `close_dress_k=1`, `hold_wheel_k=1` (C1). These are neutral or positive everywhere except Cynoscephalae (−4, within noise).
- **Turn on together, after held-out confirmation:** `push_bal_k=1` with `contact_rec_k=3` (or 2). Neither works alone. Together they fix Marathon (+29 to +32) and help Cannae and Hastings. They cost Pydna (−13): the phalanx now wins the shove against maniples, as it historically did, but nothing then makes it break up in rough ground. They also cost Pharsalus relative to C1 (−16), and a little at Leuctra: the flank-pressed Theban column cannot recover. These look like missing mechanisms elsewhere, not flaws in the two switches, but that needs checking.

## Still wrong at Marathon

- The thin Greek centre is not pushed back. A 4-rank hoplite taxis still out-pushes a 15-rank Persian/Sakae block on armour × depth (about 1.88 vs 1.57). Fixing this would need a scenario or data decision, not an engine change.
- Greek dead are too low (about 0.1-0.5% against 1.9%). Persian dead are about 11-24% against 26%.
- Callimachus is never killed.
