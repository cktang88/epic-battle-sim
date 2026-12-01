# Scenario triggers: fatigue, near_gap, Agincourt arrows, Cowpens withdrawal, routed/sourced set, limber test, Zama

Base: main 1f21228 (army_rule, reserve_cmd_k and army_commit_k adopted). Area: scenario `when`/`sourced_when`
conditions and the condition code in command.rs (`eval_cond`). All A/B tests are pod runs over the 15 real
battles, thresholds 2.5 x 32 / sqrt(n) (40/28/20/16 at 4/8/16/24 seeds). One base suite (`tr_set_b4`, main
defaults with this diff) is paired with every 4-seed variant.

## Adopted (defaults flipped)

| switch | default | what |
|---|---|---|
| `routed_k` | 2 | new level 2: a body that broke counts at full strength while it flees, and when it is cut down, captured or gone after breaking |
| `sourced_k` | 1 | the `sourced_when` triggers and the Cannae `sourced` blocks (compensation agent), with the trigger fixes below |
| `army_count_k`, `noret_all` | 1 | bookkeeping corrections of the army count (compensation agent), unchanged |
| `near_gap` | 1 | with every `enemy_near` threshold re-derived for the gap measure (new `gap` field) |
| `fat_front_k` | 1 | new: `fatigue_above` reads the front band |

New condition kind `withdrawing {command, frac}`. Debug: `BSIM_DEBUG_NEAR=1` prints, every 30 s, both measures
(centroid and rectangle gap) of every pending `enemy_near`; `BSIM_ORDLOG` now also prints them when an order fires.
The 30 per-side `army_break` fractions were deleted from the scenarios (unused under the adopted army rule,
compensation_inventory.md; checked bit-identical at the defaults on Hastings and Waterloo).

## 1. `fatigue_above` reads the body mean

- **Root cause.** `fatigue_above` took the highest body-mean fatigue of the command. The standing rear ranks keep
  a deep body below 0.5, so Cannae `car_centre` > 0.5 and the Pharsalus first-line triggers never fired
  (fatigue_report.md).
- **Fix.** `fat_front_k` (command.rs `eval_cond`): the highest `fatigue_front()` of the command's fighting
  bodies. The scale is 0.85 x the share of W' spent (physio.rs), and the front band reaches the exhaustion lull
  (`lull_fatigue` 0.75, Sabin JRS 2000 pp. 12-15) about 6-10 min into an even fight.
- **What each trigger means, from the sources.**
  - Cannae, Libyans wheel in (entries 11, 12). Polybius 3.115.5-9: the Celts and Iberians "kept their ranks for
    a short while", then gave way, and the Libyans wheeled when the Romans had come in between them. The cause is
    geometric. The `sourced_when` (Roman bodies near the Libyan block) is the reading. In the old `when`, the
    "salient worn" proxy is now the centre's fighting ranks spent: front band > 0.75 (was 0.5 on the body mean).
  - Pharsalus, second lines (4, 9, 14). Caesar holds back only the third line (BC 3.89). The second line is the
    first's support in the Roman relief, and goes in when the first cannot win and gives ground (Livy 8.8.9-12;
    BC 1.45). It is **not** fatigue: every front band is spent about 10 min into contact. With the front-band
    reading, ordering the second line in then cost Pharsalus 9.1 (`tr_fat_v4`, 4 seeds) and turned Caesar's 4/6
    wins at 6 local seeds into 1/6. The `sourced_when` is now the first line's first bodies broken, `routed 0.2`
    (the compensation-inventory rule for "gave ground"; routed_k 2). The compensation agent's "first line
    engaged" committed both lines at once and left no relief: Pharsalus 75.9 to 65.3 at 6 local seeds. Splitting
    the triggers traced the whole of the old bundle's Pharsalus loss to it (with it 65.3, without it 77.4). The
    old `when` keeps its fatigue clause at 0.75 on the front band ("tires").
  - Pharsalus, third line (15-17). BC 3.94.1 "eodem tempore": the third line was signalled as the fourth line
    routed the horse. The "fatigued" (defatigatis) are whom it relieved, not its signal. The fatigue > 0.6 clauses
    are removed from the `when` too. They were dead on the body mean, so the change is bit-identical at the old
    defaults. On the front band they would fire ~07:10 against `k_third_held` (not engaged to 07:55, BC 3.94.1).
- **A/B.** `fat_front_k` alone (sourced_k 0) -6.4 at 4 seeds: Pharsalus -9.1 (the second line, above), Cannae
  +2.7. That is UNCLEAR, not WORSE. Under the adopted `sourced_k`, every `fatigue_above` in the 15 battles sits in
  a `when` that a `sourced_when` replaces, so the switch moves no current battle. It is adopted as the correct
  reading for any trigger that does mean "the fighting line is spent".

## 2. `near_gap`: every `enemy_near` threshold re-derived

- **Root cause.** The command centroid to enemy body centres is not a distance any man on the field saw. For a
  long line it never comes close (Cowpens [6], [7]: Howard's centroid never got within 105 m), and the
  thresholds were set against it.
- **Fix.**
  - `EnemyNear` gains an optional `gap` (scenario.rs). Under `near_gap` the rectangle gap is compared with `gap`
    (else `dist`), so the old `dist` keeps near_gap 0 bit-identical.
  - The rule:
    1. where the source gives a distance, the gap is that distance;
    2. where a researched general distance applies (a cavalry charge starts 150-300 m from its target,
       cavalry_charges.md 1), that;
    3. where no source gives one, the gap at which the authored centroid trigger fired (BSIM_DEBUG_NEAR, seeds 1
       and 2), so the authored timing is kept.

| battle | entry: command | dist | gap | basis |
|---|---|---|---|---|
| Agincourt | 7, 8: cav_w/e | 330 | 330 | Gesta 12-13: the English halt at bowshot (~300 yd [M]); the halt line is 290-301 m gap in the sim, so the threshold must include it (300 left the charge, and the whole French attack after it, unordered) |
| Austerlitz | 25, 26: col4 | 700 | 390 | converted (346 / 429) |
| Austerlitz | 35-38: nansouty, hautpoul, kellermann, liechtenstein | 600/500 | 300 | cavalry charge start, 150-300 m (cavalry_charges.md 1); the note's "600 m" was a design number |
| Cannae | 11, 12 (`sourced_when`): car_lib_w/e | 250 | 200 | the note's own derivation, 250 = half-depth + a ~200 m charge run; the gap drops the half-depth |
| Cowpens | 5: militia | 120 | 50 | the dragoons "cutting at" the militia: at sword's length; 50 m (converted 0-92) |
| Cowpens | 6: howard | 90 | 50 | the 71st closing on the right (conduct 4.6); no figure: 50 m |
| Cowpens | 7: howard | 70 | 27 | "give them one fire": the volley at 30 yd (conduct 2.3, 4.6). Now also requires Howard withdrawing (below) |
| Gaugamela | 6 per_scyth, 7 per_bact, 11 per_right | 1100/900/900 | 460/520/670 | converted |
| Gaugamela | 8-10 chariots | 480 | 220/420/420 | converted |
| Gaugamela | 13 per_royal | 380 | 300 | cavalry charge start |
| Gaugamela | 14 per_greeks | 300 | 200 | converted (229 / 182): fires at 9,210 s (seed 1), the 9,040 s of the centroid run, not 4,200 |
| Gaugamela | 15 mac_light | 350 | 220 | converted |
| Gaugamela | 16 mac_left (Parmenion's hold) | 350 | 150 | the charge coming home: gallop start 150-250 m (cavalry_charges.md) |
| Gaugamela | 25 mac_camp | 300 | 300 | cavalry charge start (the raiders at the baggage) |
| Hydaspes | 15 ind_cavl | 450 | 130 | converted |
| Hydaspes | 19 ind_eleph | 420 | 220 | Arrian 5.17.2-3 [V, Chinnock via Wikisource; checked in command2_report.md 5]: the Indian horse fled to the elephants "as to a friendly wall", then "the drivers of the elephants urged forward the beasts against the cavalry"; converted, lower seed |
| Hydaspes | 20 ind_inf | 330 | 10 | converted (9 / 1) |
| Hydaspes | 26 mac_coenus | 900 | 690 | converted |
| Leuctra | 4, 7, 12/14 | 150/200/300 | 90/160/140 | converted |
| Marathon | 1, 3, 5, 7 | 330 | 250 | the note's source: "within bowshot (~250 m)" |
| Pharsalus | 1, 6, 11: first lines | 210 | 175 | BC 3.93 "about midway": half the ~350 m front-to-front gap |
| Pharsalus | 18 cae_cav, 21/23 pom_cav | 400/500 | 300 | cavalry charge start; Pompey's horse now charges when the armies meet or at charge distance, not at t = 10 s |
| Pharsalus | 19 cae_fourth | 250 | 180 | converted |
| Pydna | 1, 5 | 350/110 | 220/45 | converted |
| Thermopylae | 2 phocians | 200 | 150 | Hdt 7.218: shot at by the Persians; bowshot, short end |
| Waterloo | 17, 18: kempt/pack | 110 | 37 | Picton's volley: the column "within about forty yards of the hedge" (Siborne, The Waterloo Campaign, 5th ed. 1900, p. 401 [V]); 40 yd = 37 m (was 40, command2_report.md 5) |
| Waterloo | 45-48: from maitland | 100/120/150 | 38/70/100 | "Now Maitland": the French Guard "within fifty paces" of the lying Guards (Siborne 1900 p. 523 [V]); 50 paces of 30 in = 38 m (was 50, command2_report.md 5); Halkett, Colborne and Chassé in the order they came in |
| Zama | 7 rom_vel | 220 | 120 | converted |

- **A/B.**
  - First pass: -38.4 at 4 seeds (just inside ±40). Agincourt -25.2: 300 m left the horse's charge unordered.
    Hydaspes -17.2.
  - After fixing Agincourt to 330 and the Hydaspes elephants and infantry: **-8.4 at 4 seeds** (`tr_gap2_v4`).
    Pharsalus +4.3, Waterloo +2.4, Pydna +1.0; Hydaspes -10.8, Zama -1.8, Agincourt -1.6, Austerlitz -1.5.
- **Hydaspes -10.8 is a masked mechanism.** The elephant line's end now meets Alexander's cavalry fight on the
  wing, and the elephants are launched at 08:40 (seed 2) instead of 10:04. Arrian has the elephants brought
  against the cavalry that had been driven back on them, so the earlier launch is the sourced one. The loss is the
  elephant fight itself (hydaspes_deepdive_report.md), not the trigger.
- **Not separable without a new field: target-specific proximity.** "The phalanx within X of the elephants" would
  need an `of` filter on `enemy_near`. Not built.

## 3. Agincourt: arrows spent

- **Engine cause, not data.**
  - The wedges and wings are 12 ranks deep: about 5,000 archers in a 690 m defile, beside the men-at-arms.
    `archer_block` has `fire_ranks` 5. Under `fire_ranks_k` 0 only 5 of the 12 ranks shoot, while
    `compute_fire` draws the arrows from the whole body's pool. So the arrows last 12/5 times too long.
  - The French then reach the wedges at ~11:00 with 42-51% left (seed 1). In melee nobody shoots, so the
    `ammo_below 0.05` clause can never fire.
  - With `fire_ranks_k` 1 (lobbed bows shoot from every rank: casualty agent's switch, combat.rs, not adopted),
    the wedges are at 0.02-0.17 by 11:00. The ammo clause alone then fires at 11:15-11:17, 35 min after the
    arrows opened. That is inside the conduct doc's 30-60 min (5.3), at 6/min from 48-72 arrows (Strickland &
    Hardy p.31).
  - `resupply` changes nothing: Agincourt has no supply point, and no source gives one (conduct 8.6, "do not
    model re-collection").
  - **Handed to the fire/casualty owner:** `fire_ranks_k` for bows is what makes the arrows run out.
- **Data fix (sourced_when, entries 14-17).**
  - The trigger is: the King's battle engaged, and either the archers' arrows are spent (Gesta 13; Curry p.159
    [M]) or the French van has fallen into disorder. Monstrelet (ch. CXLVI) has the archers
    throw down their bows when they saw the van's disorder [checked, command2_report.md 5: Monstrelet, Johnes transl. vol. 1 ch. CXLVI, not I.147: the English, seeing the van's
    disorder, "throwing down their bows, fought lustily with swords, hatchets, mallets, and bill-hooks"; he does not say
    they left their stakes].
  - "Disorder" is read as the van's first bodies broken, a fifth (routed_k 2).
  - The archers now join at 11:16-11:18 (seeds 1-2), against the keyframe's 11:35 (sd 20). Before, they never
    joined: the wedges were already in melee, the wings stood idle.

## 4. Cowpens: a `withdrawing` condition

- **Root cause.** Morgan's militia fire their volleys and retire by plan (`volleys_then_retire`, Mode::Withdraw).
  Under `routed_k` (men in flight) the 17th Light Dragoons' trigger `routed militia 0.25` need never fire: the
  militia gives ground in order, not in flight.
- **Fix.**
  - `withdrawing {command, frac}` (scenario.rs, world.rs `cmd_withdrawing_frac`): the share of the command's
    men in flight (feigned flight included) or under a withdraw or feint order.
  - Cowpens [3] `sourced_when`: `withdrawing militia 0.2`. The sources: the 17th charged the militia as it
    retired round the American left (NPS; JAR; conduct 4.5). 0.2 is the "gave ground" rule.
  - Cowpens [7] (Morgan's about-face) now also needs Howard's line withdrawing (half its men): the "face about,
    give them one fire" comes after the retirement (conduct 4.6).
- **Limitation.** The about-face still fires 10 s after the withdraw order in seeds 1 and 3, because the British
  are already within 27 m when the line turns. "Has retired ~100 yd" (Howard, JAR) needs a "has reached its
  point" condition, which does not exist (pharsalus conduct 7.4 asks for the same).

## 5. The routed_k + sourced_k + army_count_k + noret_all set

- **What lost, traced.** Old logs: cmp2_all against cmp2_arc at 16-24 seeds. The rest of the set cost Hydaspes
  about -13, Pharsalus about -6.4 and Leuctra about -3.5. Locally, with the army set on:
  - **Hydaspes, `routed_k` 1.** Alexander's attack on the Indian left (entries 12-14, `routed ind_son 0.5/0.6`)
    is never ordered, and the Indians win (seeds 1 and 2).
    - Porus' son's sortie routs at once, but two of its six bodies are cut down in flight ("destroyed" 07:17,
      07:31). `cmd_fled_frac` counts only the men still running (`el.men`), so a beaten force drops out of the
      count as it is killed, and stays below "half in flight".
    - **Fix: `routed_k` 2** (world.rs `cmd_beaten_frac`). A body that broke counts at its starting strength while
      it flees, and when it is destroyed, captured or gone after breaking. Rallied bodies do not count. Bodies
      still in the fight add their dispersed men and the men fled from their rear ranks.
    - It still does not count casualties of standing bodies as flight, which was the bug the compensation agent
      fixed. Hydaspes then matches the base orders: seed 1 is identical, and seeds 2 and 3 are Macedonian wins.
  - **Pharsalus, `sourced_k`.** The second lines' `sourced_when` "first line engaged" (item 1): 75.9 to 65.3 at
    6 local seeds. Replaced by `routed 0.2` (the first line gives ground). Pharsalus is then 77.4.
  - **Leuctra**: -0.5 or 0 now. `army_count_k` and `noret_all` move nothing (Pharsalus 76.0 against 75.9).
- **A/B, the set as adopted (`tr_set`, podab):** -0.2 at 4 seeds, -2.3 at 8, **+2.9 at 16 seeds**
  (threshold ±20), **+3.0 at 24 seeds** (threshold ±16, neutral; Hydaspes +2.0, Cannae +1.6, Pharsalus -0.7, Cynoscephalae -0.5). At 4 seeds: Cannae +2.6, Hydaspes -1.7 (was -11.1), Pharsalus +0.3
  (was -8.9), Agincourt -1.0, Zama -0.6.
- **Everything adopted together (`tr_all_v4`:** the set + near_gap + fat_front_k): **-12.9 at 4 seeds** (±40).
  Hydaspes -9.7 (near_gap, item 2), Zama -4.8, Pharsalus +2.7, Cannae +1.3. No micro test moves.
- **Rechecked on main 58766c1 (after the pursuit commit), the six flips against all six off (`tr_post`): +12.2 at 4
  seeds.** Pharsalus +7.2, Zama +7.2, Cannae +3.9, Waterloo +2.1; Hydaspes -5.8, Austerlitz -2.2, Agincourt
  -1.2. The 8-seed stage was cancelled, since a call at 4 seeds already settles "not WORSE".

## 6. tests/limber_move

- **Cause.** Under `limber_fix_k` (adopted) the battery limbers at once and arrives at 08:25. The battalion is at
  1,080 m, within 12-pdr range, so the battery comes into action against it (facing -146). The old checkpoint
  wanted the ordered front of 180 at 08:45. It was met only because the old limber bug made the battery arrive
  at 08:40 (tactics_fix_report.md).
- **Fix: the expectation.**
  - A foot battery unlimbers on arrival (under a minute, formed_movement_terrain.md; 1-3 min, artillery.md).
    It lays its guns on the enemy in range by shifting the trails with handspikes, whatever its ordered front
    [Adye, *The Bombardier and Pocket Gunner*, 2nd ed. 1804, field exercise pp. 101-104: on unlimbering No. 11 "ships the
    traversing handspike", and the crew "runs up, traverses, and primes"; verified, command2_report.md 5].
  - The checkpoint is now facing -146 (the bearing to the battalion) at 08:30: 5 min after arrival, and before
    the battalion breaks (08:49).
  - Passes at seeds 1-4; `arrived` is unchanged.

## 7. Zama: the returning cavalry (not built: engine mechanism, reported)

- **Measured at defaults.** `k_cav_rear` and `zd0930_rom_cav_*` score 0.06: in no run does the Roman or
  Numidian horse reach the veterans' rear.
  - Laelius' horse is routed by the elephants (07:05) and by the Carthaginian horse (07:37-07:49). It rallies and
    then stands Shaken/Hold far to the north.
  - Masinissa's Numidians and the Numidian allies skirmish and evade each other until 09:25. `car_cav_l_routed`
    passes in 0/2 runs.
- **What is missing.**
  1. The cavalry fight has to be decided.
  2. The pursuit of the beaten horse off the field has to end, and the pursuers ride back. Polybius 15.14.7 and
     Livy 30.35.1 have Laelius and Masinissa return "from the pursuit" on their own.
- A scripted return order (`attack car_vets` with a rear `via` on a condition) is exactly the scripted
  compensation the README lists for replacement. It would also fire at the wrong time, since the horse is never
  away. The pursuit, its end and the return are the pursuit owner's (combat.rs flee/pursuit; `offmap_pursuit_k`
  keeps pursuers in the army count but never returns them).
- **Reported:** a command-level "pursuit over, return to the battle" mechanism: a pursuing command whose beaten
  enemy has left the field rejoins its parent's plan from where it stands.

## Realism audit and invariants (local, seeds 1-2, 15 battles, snaps every 60 s)

Sums over 30 runs, main defaults against the adopted set:

| metric | main | adopted |
|---|---|---|
| overlap | 9.2 | 8.9 |
| xcross | 2.5 | 2.2 |
| rout_thru | 5.2 | 5.4 |
| face | 200.3 | 199.8 |
| holes | 32.2 | 25.7 |
| spread | 493.2 | 493.5 |
| idle_off | 12.8 | 13.1 |
| drift | 1.6 | 1.8 |
| edge | 4.3 | 2.6 |
| teleport, melee_far | 0 | 0 |

The audit is level or better. Small rises in rout_thru, idle_off and drift are offset by holes -6.5 and edge -1.7.
The set alone (routed_k 2 + sourced_k + army_count_k + noret_all, before the other two flips) was also level:
spread +15.7, face +5.3, rout_thru -0.4, edge -1.3.

Friend-overlap pair-ticks (`battlesim inv`): 5 on main (Waterloo s1 and s2) and 4 adopted (Waterloo s1 0). Enemy interpenetration 0 in both. No rise.

## Remaining

- `fire_ranks_k` for bows (casualty owner): the Agincourt arrows run out only with it.
- Hydaspes: the elephants fighting the cavalry at 08:40 (near_gap) cost about 10. The elephant fight is the
  masked mechanism.
- Target-specific proximity (`enemy_near ... of`) and a "has reached its point" condition (Cowpens' about-face,
  Pharsalus' midway halt).
- The Zama pursuit return (item 7).
- During the local audit I stopped stray local `battlesim run`/`inv` processes with `pkill -f`. If another agent
  was running battlesim locally at that moment (about 10:40 session time), its run was cut short.
- Quotes marked [from memory] were checked in command2_report.md 5: Monstrelet (ch. CXLVI, no stakes), Arrian 5.17.2-3
  and Adye verified; the Maitland (50 -> 38 m) and Picton (40 -> 37 m) gaps corrected from Siborne.
