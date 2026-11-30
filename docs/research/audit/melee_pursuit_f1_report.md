# F1: melee and pursuit lethality, each mechanism on its own terms

Patch: /tmp/claude-0/f1.diff, against origin/main a5476e1 (rebased after jav_horse). Not committed. Worktree removed.
- All switches default to the old behaviour. Zama seed 1 with `{}` is identical before and after the patch: Romans lost 142, Carthaginians 17,033.
- Pod runs: 4 seeds, whole suite, labels `f1n_*`.
- Local split tables: seeds 1-2, files /tmp/claude-0/f1_scr/split{C2,G}.txt.

## Recommended set ("F1", label f1n_g)
`{"contact_face_k":3,"flank_once_k":1,"melee_mult":6,"melee_kill_k":1,"standoff_k":1,"steel_k":0.05,"cav_cav_k":0.4,"melee_class_k":1,"flight_physio_k":1,"pursuit_enc_k":1,"impact_once_k":1,"push_once_k":1}`

Optional: add `push_coh_k:1` (label f1n_d). It is a formula, it replaces the hidden ×10, and it scores +5.1 against g, which is within noise.

Keep `leth_k` and `collapse_k` off (see section 5).

## 1. Melee: one unit conversion, then per-matchup inputs

### What was wrong
1. **Kill fraction.** The 0.11 is a missile ratio. Caesar BC 1.45-46 (fetched this session, MIT Classics) shows Ilerda was five hours under missiles from higher ground: "no weapon was thrown at them without effect". Swords came only at the end. So the 0.11 belongs to armoured, shielded men under missiles, not to hand-to-hand fighting.
2. **melee_mult 0.1 was fitted to whole-army totals.** The fit hid the real cause, which is the sim's engaged man-minutes:
   - In Act::Melee the median contact width is only 2-7% of the front at Marathon and Zama (snapshot `kw` with contact_face_k=3).
   - At Marathon the Persian blocks face 116-151° instead of 180°, so they meet the taxeis corner-on (audit F9).
   - At Zama, maniples pile up on one enemy body. For example, eight principes/triarii sit at the same spot on element 217 at 07:50 with w=0.
   - So the sim's engaged man-minutes are about 13× (Zama, 22k vs ~288k estimated) to about 30× (Marathon, 8k vs ~234k) below a real line-to-line face-off.
   - That shortfall is geometry and tactics. Lethality should not be inflated to cover it.

### The new form
Casualties per engaged man per minute = `blow(weapon class) × q × formation melee_mult × defeat_prob(pen, armour) / melee_def × reach/standoff × steel × M`, where M = `melee_mult`.

New terms (switches):

| switch | what it does | source |
|---|---|---|
| `melee_kill_k` | kill share = 0.27 × (1 − 1.12 × protection.melee), clamped to [0.03, 0.27] | Two anchors: unarmoured men 1:2.5-3 (Napoleonic aggregate, loser_wounded.md §2) gives 0.27; armoured legionary (prot 0.55) at Ilerda, 70 of 670, gives 0.104. Mechanism: Vegetius 1.12, armour guards the vitals. |
| `melee_class_k` | a unit's blow rate is its weapon-class mean (spear, pike, sword, missile-foot sidearm, firearm; lance, heavy, medium, light horse), so quality enters once (q) | constants audit D-1: within a class, `melee` correlates 0.5-0.7 with quality |
| `standoff_k` | a body held at an intact hedge's points is struck by the pikes at the same reduced rate as its own blows reach them | Livy 44.42.8 ("not more than 100" Romans fell); Plut. Aem. 20; Polyb. 18.29-30 |
| `steel_k` 0.05 | foot with firearms against foot: share of contact time in which steel crosses | du Picq; Muir; US Civil War sabre and bayonet wounds ~0.4% of wounds treated (Medical & Surgical History; memory-grade [M], verify) |
| `cav_cav_k` 0.4 | horse against horse swirls rather than standing locked | Arrian 3.15.6: ~60 Companions fell in the hardest horse fight. Without this, Gaugamela's Thessalians were wiped out (Gaugamela pass rate 16 → 10). |

**M = 6, set once from Zama.** Legion against Carthaginian veterans: Roman dead >1,500 (Polyb. 15.14.9), ~1,300 of them in the infantry fight. The estimate of engaged man-minutes is:
- phase 1-2: 1,200 m front × 2 ranks for 60 min;
- phase 3: about 2× the front for 30 min;
- total about 288k engaged man-minutes. The duration is an assumption (Vegetius 3.9: "two or three hours").

That gives 0.0045 dead per engaged man-minute, or 0.043 casualties per engaged man-minute at kill 0.104. The engine's matchup rate at M=1 is 0.0070, so M = 6.

### Per-matchup check, no further fitting
Analytic engine rate, steady and fresh troops, class blow, M=6:

| matchup (striker → victim) | cas / engaged man-min | kill | dead / em-min | sourced band (dead / em-min of face-off) |
|---|---|---|---|---|
| Zama: veterans → legion (anchor) | 0.050 | 0.104 | 0.0052 | ~0.0045 (Polyb. 15.14) |
| Zama: Celtic mercenaries → legion | 0.025 | 0.104 | 0.0026 | same band |
| Marathon: sparabara → hoplite | 0.0049 | 0.104 | 0.00051 | ~0.0006 (Hdt 6.117: 192 dead; 6.113 "a long time", ~60 min × ~3,900 engaged) |
| Marathon: Persian/Saka → hoplite | 0.0076 | 0.104 | 0.00079 | same band |
| Pydna: pike → legion, with standoff | 0.015 | 0.104 | 0.0016 (0.0039 without) | ≤0.0008 (Livy 44.42.8 ≤100; "within an hour" [M]) |
| Pharsalus: legion → legion | 0.040 | 0.104 | 0.0041 | ~0.004 (BC 3.99: 200 + 30 centurions; duration [J]) |
| Agincourt: French MAA → English MAA | 0.031 | 0.043 | 0.0013 | English dead 112-600 (sources vary) |
| Gaugamela: Persian horse → Companions | 0.040 | 0.134 | 0.0053 | ~0.005 (Arrian 3.15.6; ~800 riders × 15 min) |
| Line → line, bayonet | 0.0022 | 0.27 | 0.0006 | "rarely to steel" |

**Zama against Marathon.** One M fits both. The 10× gap in dead per engaged man-minute is the matchup:
- defeat_prob of a Persian sidearm (pen 0.40-0.45) against hoplite armour and shield (0.675) is 0.18-0.22, against 0.40 for a Libyan against a legionary;
- the light-foot blow rate (0.0072) is less than half the sword class (0.0169).

So the missing factor was armour and weapon class, as data already held them. Era and contact time are not needed. Hdt 9.62.3 supports the reading: the Persians were "without armour, untrained".

**Sim-measured melee casualties per engaged man-minute** (local seeds 1-2, F1):
- Zama Romans: 0.039;
- Pharsalus Caesarians: 0.041;
- Pydna Romans: 0.030;
- Marathon Greeks: 0.0055.

Bayonet era: melee is 1.3-2.7% of Waterloo losses (378/28k French, 464/17k Allied).

## 2. Pursuit

`pursuit_enc_k` replaces the ×10, the per-unit `pursuit` value and `bonus_vs` (constants audit X-4/D-4). The kill rate is:
- `min(ρ_fugitives × shared front × max(v_pursuer − v_fugitive, 0), pursuit_blows × engaged)`
- times defeat_prob(pen, body armour without shield)
- times light (0 at night; Thuc. 4.96.8).

Inputs:
- v_pursuer: a horse at the run (a walk once blown); foot from `physio::effort_speed` at charge effort under its full load.
- `pursuit_blows` = 0.8 per minute per engaged pursuer. This is the only constant. It is the old horse rate (0.08 × 10), kept as the unit conversion and not refitted.

`flight_physio_k` (constants audit P-12):
- Foot fugitives move by the physio effort model: effort 0.90 → 0.75 of VO2max as W' is spent, with the load × (1 − 0.4) once shield and pack are shed (armour_masses.md: aspis ~25%, scutum ~45%, pack ~50% of load). So fugitives tire.
- Formed foot under full kit cannot outrun lightened fugitives, so foot kills only the blocked or spent.
- Horse (7 m/s against ~2.5) catches foot.
- `foot_pursuit_k` is not needed.

Earlier interim switches are kept for A/B but are superseded: `pursuit_rate`, `pursuit_armour_k`, `pursuit_catch_k`.

## 3. Double counts removed (F5, F7)

`impact_once_k`:
- The impact (casualties plus deform) resolves the charge.
- charge_bonus no longer multiplies power and pressure.
- The bonus is still used for the cavalry-recoil test.

`push_once_k`: one displacement of 0.5 × push, used for both the segments and the body (was 0.6 and 0.5).

`push_coh_k` (optional):
- Replaces the hidden 0.03 × 10 = 0.3/min.
- New form: cohesion lost = ground given while cramped ÷ the slack between ranks, (ranks − 1)(rank_d − 0.45 m).
- At full push it is about 9× faster than the constant. Measured +5.1 against g (Leuctra +10.8, Pharsalus −11.9): unclear.
- `push_coh` names the old constant.

## 4. A/B results (pod, 4 seeds, real-battle sums)

### Summed deltas
| variant | vs base | vs (a) |
|---|---|---|
| (a) contact fix only (cf3, fo1) | −39.1 | — |
| (a′) cf3, fo2 + F1 (g2) | −45.6 | — |
| **(b) F1 (g)** | **−35.0** | **+4.1** |
| (c) F1 + leth (k15, cap30, free 0.25) | −48.4 | −9.3 (−13.4 vs g) |
| (d) F1 + push_coh_k | −29.9 | +9.2 |

fo1 against fo2 within F1 is +10.6 for fo1, which agrees with the coordinator's staged +14.4 / +18.1 (both noise). I chose **flank_once_k=1**: crowding is the one real compression term (Ammianus 31.13; compression_crush.md §4).

### Per battle (base → a / b / c / d)
| battle | base | a | b (F1) | c | d |
|---|---|---|---|---|---|
| agincourt | 79.8 | 78.0 | 73.4 | 72.1 | 75.4 |
| austerlitz | 85.9 | 71.6 | 83.9 | 87.3 | 85.3 |
| cannae | 72.5 | 65.3 | 60.9 | 59.3 | 60.7 |
| cowpens | 80.6 | 82.2 | 79.1 | 78.0 | 73.9 |
| cynoscephalae | 76.0 | 78.4 | 75.9 | 67.0 | 80.0 |
| gaugamela | 77.2 | 84.3 | 73.3 | 70.3 | 73.9 |
| hastings | 70.4 | 66.8 | 67.9 | 68.7 | 69.3 |
| hydaspes | 81.8 | 81.5 | 76.1 | 77.7 | 79.1 |
| leuctra | 53.6 | 51.5 | 45.6 | 46.1 | 56.4 |
| marathon | 73.5 | 53.5 | 75.0 | 75.1 | 75.0 |
| pharsalus | 97.2 | 95.4 | 96.1 | 95.4 | 84.2 |
| pydna | 79.3 | 71.3 | 83.3 | 83.6 | 84.4 |
| thermopylae | 74.7 | 77.0 | 73.5 | 71.4 | 72.7 |
| waterloo | 70.3 | 70.3 | 72.0 | 71.6 | 70.4 |
| zama | 82.4 | 89.0 | 84.2 | 83.2 | 84.6 |

What F1 recovers from the contact fix:
- Marathon +21.5;
- Pydna +12.0 (the standoff gives Livy's ≤100);
- Austerlitz +12.3.

## 5. leth_k / collapse_k
They are not the correct form any more.
- leth_k was sized as 30× a bloodless base (melee_lethality_report.md). On the calibrated melee it is a second "losers die" term: c is −13.4 against g, with Cynoscephalae −8.9.
- In F1 the loser already dies more, by mechanisms:
  - the kill share rises for unarmoured losers;
  - its own blows fall with cohesion and morale;
  - pursuit kills follow Δv and armour.
- collapse_k is likewise untested and stays off.

## 6. Split per battle, against anchors
Local, seeds 1-2 mean. Columns are casualties by cause: fire / melee / pursuit, then killed. C = contact fix; F1 = recommended set.

| battle, side | C: F / M / P, killed | F1: F / M / P, killed | anchor |
|---|---|---|---|
| Zama Romans | 60 / 16 / 196, 266 | 58 / 854 / 940, 881 | >1,500 dead (Polyb. 15.14) |
| Zama Carthaginians | 990 / 34 / 5,552, 6,964 | 820 / 1,446 / 5,744, 4,554 | ~20,000 dead + about as many captured |
| Marathon Greeks | 211 / 1 / 76, 87 | 102 / 44 / 4, 37 | 192 dead (Hdt 6.117) |
| Marathon Persians | 0 / 30 / 3,336, 2,009 | 0 / 1,732 / 5,874, 3,445 | 6,400 dead, mostly at the ships and marsh |
| Pydna Romans | 114 / 60 / 1,604, 1,683 | 4 / 1,035 / 687, 460 (melee dead ≈108) | ≤100 (Livy 44.42.8) |
| Pydna Macedonians | 850 / 64 / 3,898, 5,970 | 505 / 1,568 / 4,562, 4,364 | 20,000 (Livy) |
| Pharsalus Caesarians | 1,303 / 26 / 586, 724 | 1,210 / 945 / 728, 914 | 200 + 30 centurions (BC 3.99) |
| Pharsalus Pompeians | 808 / 29 / 11,930, 20,994 | 882 / 954 / 8,010, 4,290 | 6,000-15,000 killed, 24,000 captured |
| Cannae Romans | 550 / 59 / 8,188, 14,785 | 440 / 1,100 / 8,420, 12,016 | 48,000-70,000 (Livy 22.49, Polyb. 3.117) |
| Cannae Carthaginians | 1,706 / 106 / 3,415, 2,606 | 1,060 / 2,068 / 3,828, 2,384 | ~5,700, mostly Celts in the centre (Polyb. 3.117.6) |
| Gaugamela Macedonians | 908 / 26 / 928, 621 | 1,076 / 687 / 1,152, 842 | 100-500 |
| Waterloo French / Allies, melee | 42 / 39 | 378 / 464 | bayonet "rarely to steel" |

- Melee now carries the Carthaginian centre's dead at Cannae, Persian melee at Marathon, and Macedonian melee at Pydna.
- Victors' melee dead are right per engaged man-minute (section 1). Victors' totals are still low, because the sim has 13-30× fewer engaged man-minutes than a real face-off.

## 7. Battles more than 5 below base under F1, and the missing mechanism
| battle | Δ | missing mechanism |
|---|---|---|
| **Cannae** | −11.6 | crescent_holds 75% → 0%, ratio 50% → 0%, rear_taken 100% → 50%. The Celts now take real melee losses (car_killed 25% → 50%, closer to Polybius' 4,000), and they break under **morale's loss drain**, which was calibrated to bloodless melee. In history they lost ~20% and bent back without breaking. Relief by depth (fresh ranks replacing the fallen, Polyb. 3.113) does not offset loss-rate morale. Morale agent's scope. |
| **Leuctra** | −8.0 | boeotian_army_holds 75% → 25%. The column and the Sacred Band rout after 30 min of melee at only 6% loss; drain is **army 67%**, flank 18%. Spartiate quality makes the Spartans the deadlier side at the front even though the column wins the shove (see the lethality report). Missing: depth that replaces casualties at the front, and army-level drain (morale agent). push_coh_k gives +10.8 here. |
| **Agincourt** | −6.4 | fr_losses 100% → 25%, ratio 50% → 0%; Henry and d'Albret leader checks. English MAA now bleed against the French MAA at a fair rate. Missing: the French were fighting blown (in mud) and crushed (crush_k is off), and the English archers killed with mallets in the press. The **fatigue→blows** dependence (constants audit X-13) and compression must reach melee. The French killed_total also needs the single field-killing path (F10). |
| **Hydaspes** | −5.7 | ind_losses and ratio fall. Indians trapped by Coenus' horse and their own elephants (Arrian 5.17) are now killed at the 0.8 blows/min cap, at unarmoured rate. Missing: the encirclement crush (elephants trampling their own side), and a source for the blow-rate cap itself. |

Others between −5 and 0: Gaugamela −3.9 (horse fights; cav_cav_k recovered from −11), Hastings −2.5, Cowpens −1.5, Thermopylae −1.2.

## Interactions with morale (do not edit morale.rs)
- Casualties counted by morale now include 5-60× more melee wounded. The loss-rate drain and army demoralization see this.
  - Cannae, Leuctra and Pharsalus with push_coh_k all break bodies on loss rather than on order.
  - Morale's loss term should key on killed (visible dead) and on the rate in the body's own front, not on all men removed.
- Surrender (morale.rs) still adds captures and kills that are not in "casualties by cause". For example, Leuctra F1: Boeotians lost 3,167, of which 954 are by cause. That is the morale agent's capture path (F10).

## Sources fetched this session
- Caesar BC 1.45-46: classics.mit.edu, Civil Wars book 1.
- One web search for killed:wounded ratios found no usable melee ratio. No Haiku/subagent tool was available.
- Everything else is from docs/research (melee_dynamics.md, rout_pursuit.md, wounds_lethality.md, loser_wounded.md, armour_masses.md, classical_melee_passages.md, constants_audit.md).

## Open items
- Duration assumptions in the Zama anchor and the Marathon check. Both bands are ±2×.
- The US Civil War 0.4% bayonet figure is memory-grade [M].
- pursuit_blows 0.8 is unsourced; it is kept as the old horse rate.
- Kill fractions for pursuit (0.45), impact (0.3) and fire are untouched (constants audit X-23).
- Horse W' for mounted flight (C-10) is not done.
- bonus_vs remains in melee; only pursuit drops it.
