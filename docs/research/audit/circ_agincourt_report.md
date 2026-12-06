# Agincourt: phase-by-phase check that the score holds for the right reasons (dpm_, 2026-12-02)

Base: origin/main 746cd04 (phase pass); the order change re-checked on 5103674. Pod seeds 9-16 (`dpm_nerve_b16`) and local seed-1/2 traces (60 s snapshots). One data change (P8).
Sources: Monstrelet, the Gesta Henrici Quinti ch. 13 and the secondary works as cited in scenarios/agincourt.json
and docs/research/grading/agincourt.md. Times are the scenario frame.

## Troops' state and ground (already encoded)
English rest low (hungry, sick, a wet night; the anchor value 0.3 used elsewhere), ground_wet 0.95 on newly sown
plough, rain easing over the morning, stakes before the archers, the woods closing the field to about 700 m. No
missing circumstance was found.

## Phases

| Phase | History | Sim (8 seeds; seed 1) | Match |
|---|---|---|---|
| P1 10:30 deployment | English one line between the woods; French van, main battle a bowshot behind, rear; mounted wings | all 10:30 keyframes 0.98-1.00 | yes |
| P2 10:50 Henry advances to bowshot, stakes re-planted | Gesta; Monstrelet | disp_en_1050 0.99, archers 0.98-0.99 | yes |
| P3 the mounted wings charge and are repulsed | Monstrelet [V] | cav_fails / cav_fails_e 1.00; k_cav_no_archers 0.89 | yes |
| P4 the van walks through the mud under the arrows and reaches the men-at-arms | Monstrelet; Gesta | van ordered 10:46, in contact 10:57-11:00 (k_van_ma_first 0.65 against the frame's 11:10), k_arrows_van 0.81 | yes (timing within the frame's sd) |
| P5 the press; the archers fall on the flanks when their arrows are spent | Gesta ch. 13 | the van is in the press (k_van_ma_press 0.84). The archers' first contact is 10:57 (k_archers_melee 0.16, frame 11:35): the wedge archers between the battles are struck by the van's front as it arrives, before their own order to fall on (11:15+, on arrows spent) | **first divergence**, of timing: the wedge archers in contact from the van's arrival. Monstrelet has the French drawn toward the banners of the men-at-arms; where the wedges stood is a reading (the grading frame) |
| P6 the main battle comes up into the press | Monstrelet "the living fell on top of the dead" | main battle ordered 10:58, in the press 11:15-11:20 (k_main_press 0.88); routs 11:31-11:58, so at the 11:45 keyframe it is breaking (disp_main_1145 0.27) | yes for the event; the keyframe's 11:45 is the frame |
| P7 the rear flees; Marle's 600 charge | Monstrelet [V] | k_rear_fled 1.00; Marle's charge never makes contact (k_rear_charge 0.23): ordered 11:53-11:57 when the main battle is half routed, it breaks on its way in (seed 1: morale 0.85 -> 0.46 by 12:00 from the army break) | no |
| P8 the English hold the field and take prisoners | Gesta ch. 13 [S]; Monstrelet [V] (grading section 7) | before: the archers' `attack vanguard` (pursue false) keeps them walking after the fleeing van: archer centroid y 1200 -> 550-800 by 12:10-12:30, the English centroid 450-510 m forward (disp_en_1230 0.11-0.15). After: once the main battle is half in flight (the moment the script's rearguard flees, Monstrelet [V]) the four archer commands walk back to their own front on the line of the press, y 1190 (disp_en_1230 0.65-0.81) | no -> yes |
| Losses | French dead ~6,000 incl. prisoners killed; English light | French killed 14.3% (band 30-50%); English 9.2% lost (en_losses 0.92) | partly |

## Verdict
The score holds for the sourced reasons: the mud (ground_wet 0.95, plough) slows the van under the arrows, the
mounted wings fail at the stakes, the van is crushed in the press between the woods, the main battle comes into
the same press and the rear flees. Divergences:
- **P5** is a reading of where the archer wedges stood, not a mechanism.
- **P7, Marle's charge** depends on the army-break contagion (cohesion/morale owners).
- **P8, fixed as an order:** the English did not pursue; they stood where the dead lay before their line and
  took prisoners (Gesta ch. 13 [S]; Monstrelet [V]). New orders: `eng_arch_w`, `eng_wedge_w`, `eng_wedge_e`,
  `eng_arch_e` move back to their own front at y 1190 (the King's battle's line in the press), walking, facing
  north, `when` the main battle is half routed: the same trigger the script already uses for the rearguard's
  flight on "witnessing the defeat of the two others". The underlying semantic (an attack on a command whose
  bodies have fled keeps the attackers walking after its fugitives although `pursue` is false) is engine and is
  recorded.
- **French dead** low: the prisoner killing is not modelled and pursuit lethality is the casualty owner's.

## Results
- Hold-the-field orders, 16 seeds: on 4c36dd1 86.0 -> 87.0 (disp_en_1230 0.08 -> 0.81); on b6692aa and on
  5103674 (with `nerve_once_k`) 85.5 -> 86.0 (disp_en_1230 0.15 -> 0.65); en 15-16 of 16 both ways; other checks unchanged.
- inv on Agincourt seeds 1-4 with the new orders (on 5103674): 0 on every count.
- `nerve_once_k` (landed for Marathon): Agincourt 24 seeds 86.1 -> 86.1.

## Engine follow-up: `no_pursue_k` (adopted, default 1)

Root cause of P8 (two parts, seed-1 traces):
1. `"pursue": false` was read as `pursue_ok = false`, the same as an order that says nothing, so the English
   'limited' doctrine still counted a body in attack mode as `ordered` to follow the routed (tactics.rs pursuit
   temptation, p 0.9 a roll): the archers went "Pursuing" after the French van.
2. An attack by name keeps re-aiming every 90 s at the target command's centroid of fighting bodies, which after
   the rout is a rallied remnant 600-800 m off (van_a 6 Rallying at y 392, then y 2), and the foot's order-stick
   seeks out that remnant within 1,500 m (`ordered_target_el`).

Fix (general): an order with `"pursue": false` binds as the 'never' pursuit doctrine (only the
temptation/obedience roll remains; no army-wide pursuit), and once the named enemy command is half fled
(`cmd_fled_frac` >= 0.5, the routed measure) the attackers keep their last stations and do not seek its remnant.
Sources: Hdt. 6.113 (the wings "suffered the routed to fly"); Gesta Henrici Quinti ch. 13 [S] and Monstrelet [V]
(the English stood among the dead and took prisoners).

Gate (base 69cf335, switch off vs on):
- Pod A/B (`dpm_nopur`): 4 seeds +16.0, 8 +9.5, 16 +5.8, 24 **+5.2** (threshold 16): not WORSE. 24 seeds: Pydna
  83.8 -> 88.1, Hastings +1.0, Cannae +0.7, Leuctra -0.7, Hydaspes -0.4, others within 0.3; tests unchanged.
- inv 15 battles x seeds 1-4: 0 on every count.
- Audit 15 x 4: drift_idle 0.00 -> 0.00, overlap 0 -> 0, rout_thru 0.10 -> 0.10, face3 296.4 -> 293.4,
  holes 17.5 -> 18.7, idle_off 8.2 -> 8.8. Not worse by drift_idle.
- Agincourt 16 seeds without the P8 orders: disp_en_1230 0.17 -> 0.41; with them 0.65 -> 0.77, fidelity 86.0 ->
  85.9. The P8 orders are still needed: after the van breaks the archers legitimately go out at the main battle
  and Marle's charge and then return to their own stations, not to the press line where the dead lay.

## Engine follow-up: `plate_blow_k` (adopted, default 1), harness weight, the French dead

**Blows against plate.** The design values (melee_pen 0.5-0.75 against protection.melee 0.75) are replaced, for hand
blows on a unit with `plate_mm`, by Williams' measured energy to defeat plate (55/110/175 J at 1/1.5/2 mm, p. 172
[V]; E = 55 t^1.67) against the blow energy (sword or axe 60-130 J, strong two-hander to ~200 J: Williams 2003
9.4 via Devereaux 2019 [S]). Derivation and limits: melee_armor.md 7.2a. A 1415 harness (1.5-2 mm) is defeated by
5% of sword or axe blows (the default, so the archers; design 0.19) and 42% of the men-at-arms' blows (design 0.51).
- Pod A/B (`dpm_plate`, base 41b347e): 4 seeds +3.1, 8 +1.6, 16 +0.9, 24 **+0.7** (thr 16); Agincourt 86.3 ->
  87.0, every other battle and test +0.0 (no other unit has plate).
- Agincourt 16 seeds (local): French losses p50 26.1 -> 28.2%, French dead median 0.148 -> 0.162, English losses
  p50 4.2 -> 4.0%.
- inv Agincourt seeds 1-4: 0 on every count (other battles bit-identical).
- Rebased on 67e7207 (halt_feed_k), Agincourt 16 seeds off -> on: 85.1 -> 84.6, French losses p50 31.4 -> 28.5%,
  English 5.3 -> 5.4%: neutral within noise.

**Harness weight.** Williams' "seldom more than 15 kg" against Askew's "typically 30-50 kg": weighed originals are
16-26 kg plus a 2-4 kg helmet; Askew's replicas were 35 +- 5 kg with the arming doublet. With doublet and weapons a
man-at-arms carried ~27-36 kg; `load_kg` 30/32/34 is kept (melee_armor.md 7.2b).

**Where the French dead come from (seed 1, French casualties by cause).** Fire 1,471 (killed 368, share 0.25);
crush 1,433 (all killed); melee 157 (0.44); pursuit 554 (0.45). The Gesta (c. 13, Southampton translation [V]):
"almost all of them ..., as soon as they were laid low on the ground, were instantly consigned to death, either by
those who laid them low or by those that followed them"; "the living fell upon the dead, and even those falling
upon the living were killed"; afterwards the English separated "the living from the dead" in the heaps to keep
them as prisoners. The engine already finishes the fallen in a packed press (press_k kill share k + (1 - k) packed)
and smothers men in the crush. Two quantities have no source: the rate at which blows that do not defeat plate
knock men down, and the share of the arrow-wounded lying in front of the English line who are killed when the
press comes over them. A "downed in armour" state is therefore not modelled.

## Engine follow-up: `blow_fatigue_k` (adopted, default 1)

The fatigue factor on melee power, 1 - 0.6 x fatigue, was a design value. Measured striking force under fatigue:
punch force -4.26% (strongest efforts -4.6%, weakest -9.8%) in ten amateur boxers brought to RPE >= 18
(Bioengineering 12:1355, 2025 [V]); no punch-force or neuromuscular decrement over amateur bouts and sparring
(Finlay et al. 2023, Eur J Sport Sci, meta-analysis [S]). RPE >= 18 is the engine's emptied W' (fatigue 0.85), so
the factor is now 1 - 0.05 x fatigue (melee_armor.md 7.5a). Fewer blows from tired men stay in the duty cycle and
the lulls.
- Pod A/B (`dpm_bfat`, base 863e298): 4 seeds +27.6, 8 +14.4, 16 +12.2, 24 **+12.1** (thr 16): not WORSE.
  Pharsalus 75.9 -> 82.6, Leuctra 64.3 -> 71.0, Hastings +1.3, Austerlitz +1.1, Cowpens +1.1, Gaugamela +1.0;
  Agincourt 87.5 -> 85.4, Cynoscephalae 80.1 -> 78.2, Hydaspes -1.4; tests within 2.3.
- inv 15 battles x seeds 1-4 (on 67e7207): 0 on every count. Audit 15 x 4: drift_idle 0.00 -> 0.01, overlap 0 -> 0,
  rout_thru 0.02 -> 0.05, holes 20.8 -> 17.9, idle_off 7.9 -> 9.3.
- Agincourt loses 2: the French men-at-arms, spent by the advance through the mud, now strike almost as hard as
  fresh men. The sources' "could scarcely lift their weapons" is not a measured loss of force.

## Collapse and respite drops (mpa_, 2026-12-06)

Gate JSONs: collapse_file_k 1 + obj_taken_k 2 (lull_run/cgot, 15 x 24 on 6cca774) Agincourt 83.3 -> 81.1;
respite_k 1 + lull_hold_k 1 (lull_run/cg5, on 2493b17) 83.3 -> 76.9. Runs on d131853 / a3230a8, seeds 1-4, 120 s
snapshots (scratch /tmp/claude-0/dpm/mpa/ag).

- **Bimodal outcome.** Where the French break early (~11:35) English losses are 0.07-0.10; where they break late
  (~12:20) they are 0.20-0.28 and the flank archers and wedges rout 11:46-12:20. collapse_file_k moves seeds between
  the two modes (s1 early -> late with it on); the points it costs are fr_breaks +0.68 and en_win +0.39 (the French
  breaking late or not at all in some seeds), dalbret_killed -0.51 better. No single new mechanism.
- **Respite, seed 3 (French win, English 0.89 lost).** The King's battle (centre) 1 leaves its melee with the
  Constable's vanguard 6 for a lull at 11:04 and stands Idle 2-9 m from it with its lull timer run out, its facing
  swinging -12 -> -60 -> +108 -> -66 deg; at 11:13 Alencon's main battle 3 charges it, the aspect reads Rear, and the
  pre-contact test (p_break 0.08) breaks it at morale 1.00 with 5% lost (roll 0.07). In the base the body stays in
  melee 10:58-11:20 and is never tested. English bodies take 101 pre-contact tests in s3 with the respite against 50
  without. combat.rs exempts "one standing a few yards off in a lull between bouts", but judges the lull by its
  timer (lull_left).
- **Tried, not landed: lull_lock_k** (the lull judged by the ground: formed enemy foot within bout_step_m of foot
  that has fought). Seeds 0-7: base 82.1 (English win 7/8), lull_lock 81.5 (7/8), respite + lull_hold 78.6 (5/8),
  + lull_lock 79.8 (5/8). It does not stop the French wins, so the s3 path is one of several; parked
  (/tmp/claude-0/dpm/mpa/lull_lock_parked.patch). The rest of the respite drop is open: the next trace is the
  other two French-win seeds of 0-7 under respite.

## Respite: the three French-win seeds (phr_, 2026-12-06)

Setup: `respite_k` 1 + `lull_hold_k` 1 on d131853, with `--events` and 120 s snapshots (scratch
/tmp/claude-0/dpm/phr/ag). The eval's seeds are 1-8 (`seed0 + k + 1`). The French win seeds **3, 5 and 8**; the
English win 1, 2, 4, 6 and 7. In the base, the English win all three, and the French army breaks at 11:31-11:37
(29-44% lost).

**The common mechanism.**
- In all three seeds, the mean morale of the French vanguard and main battle bottoms out at 0.61-0.64 at 11:40.
  It then rises to 0.79-0.86 by 12:40, while 10-14 of their 20 bodies are still in melee or a lull.
  - In the base, the same mean is 0.28 at 11:40 and the French army has broken.
  - Seed 5: 0.63 at 11:40, 0.77 at 12:00, 0.86 at 12:40.
- Meanwhile the English wedge archers go down: from 0.75 to 0.44 between 11:40 and 12:40 in seed 5.
- Seed 5, Archers (left wedge) 3: in hand contact from 10:56, morale falls from 0.93 to 0.27 (loss term
  0.004-0.009/min), and it routs at 12:31. In the base it is never engaged after 11:37 (morale 0.95).
- The English army breaks at 12:35 (s3), 12:57 (s5) and 13:13 (s8), each at 44-45% lost.

**Why the French recover.**
- `respite_k` (morale.rs, `respite`) gives the share of a tick with no blows the ordinary recovery, but only when
  `push_tick` <= 0. That is the side that is not being pushed back.
- The deep French columns win the shove, so they recover face to face. The archers are pushed, so they do not.
- Sabin p. 7 [V]: rotation is the attacker's advantage, and the defender gets no rest. At Agincourt, though, the
  French were pressed from behind (compression_crush.md) and could not step back to a safety distance.
- The seed 3 route (the King's battle broken before contact in a lull whose timer had run out; `lull_lock_k`) is
  one way the same long fight ends.
- Next mechanism, as the BATTLE_TODO respite line already names it: **no respite for packed men** (Sabin p. 16).
  Recovery would be withheld from a body pressed from behind (`packed`), and the lull would give nothing back to a
  front that cannot fall back.
