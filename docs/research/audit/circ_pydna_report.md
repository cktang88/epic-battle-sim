# Pydna: phase-by-phase check that the score holds for the right reasons (dpm_, 2026-12-02)

Base: origin/main 746cd04. Pod seeds 9-16 (`dpm_nerve_b16`) and local seed-1/2 traces. Docs only. Sources: Livy
44.40-42 and Plutarch *Aem.* 16-22 as verified in the scenario notes and docs/research/grading/pydna.md **[V]**.
Times are the scenario frame (battle from 15:00; Plutarch 18: the fight began about the ninth hour).

## Phases

| Phase | History | Sim (8 seeds; seed 1) | Match |
|---|---|---|---|
| P1 14:30 deployment | Phalanx on the plain, Chalkaspides right, Leukaspides centre; Roman line before the camp (Livy 44.40-41) | pd1430 keyframes 0.91-1.00 | yes |
| P2 15:00 the loose horse at the river | Livy 44.40.4-6; Plut. 18.1 | k_river 0.74; Thracians break before the river guard 15:12 | yes |
| P3 15:50 the phalanx strikes the Paelignians | Salvius throws the standard; their first ranks are cut down; the rest fall back toward Olocrus, not yet in flight (Livy 44.40.7-8; Plut. 20.1-5) | k_phalanx_pael 0.96 (contact right). But the Paelignians lose 0.7-0.8% (pael_hurt 0.14, pyd_pael_killed 0.28-0.35); seed 1: 10 of 1,000 men, 90 m given in 15 min, morale 0.90; they stand at (3217,2713), 240 m short of the ground they fell back to (pd1600_rom_pael 0.45) | **first divergence** |
| P4 16:10 gaps open; cohorts into the openings | Plut. 20.7-9; Livy 44.41.1-2 | gaps_then_rout 1.00, k_leg1_chalk / k_leg2_leuk 1.00; but the legions are 300-400 m off the keyframe points (pd1610_leg1/2 0.32-0.36) | partly |
| P5 the phalanx breaks; the 3,000 picked men die in their ranks | Livy 44.42; Plut. 21 | mac_breaks 1.00, agema_dies 1.00, d1615 agema 0.96; seed 1: phalanx routs 16:08-16:40 | yes |
| P6 Perseus and the horse leave unhurt | Livy 44.42.2 | k_cav_never 0.67, cav_never 0.62 | partly |
| Losses | ~20,000 Macedonian dead, 11,000 captured; Roman dead 80-100 (Livy 44.42; Plut. 21) | Mac dead 35.7% (band 63-79%), captured 15.2% (34.6%); Roman dead 1.9% (band 0.2-0.5%) | no |

## Verdict
The win, the order of events and the phalanx's collapse after the gaps open hold for the sourced reasons: the
front is invulnerable while compact (phalanx_front 1.00), it breaks only after the gaps (gaps_then_rout), and the
picked men die in place. The score does **not** rest on P3 or the losses:
- **P3:** the pike hedge kills almost no one in the Paelignians' rush. Plutarch 20.2-3 has them hacking at the
  sarissae and being run through; the engine's pike front against a frontal rush is the Pydna/Leuctra-mechanisms
  owner's (pedem_k, push). No input change: the Paelignians' order already sends them in on Salvius' standard.
- **Roman dead 6x too high:** the casualty and pursuit owners (combat.rs flee/pursuit). Seed 1 has Roman
  maniples (Legio I hastati) routing at 16:24-16:39 inside the gaps, which no source has.
- **Macedonian dead half the source:** pursuit lethality (same owner).

## Results
No data change. `nerve_once_k` (landed for Marathon): Pydna 24 seeds 86.2 -> 86.7 (noise).

## P3: the charge on the thrown standard (`standard_k`, adopted; `rush_k` left off)

Sources: Salvius hurled the standard into the enemy and "the Paelignians rushed upon the spot (for among the
Italians it is an unnatural and flagrant thing to abandon a standard)" (Plut. Aem. 20.1-2); Livy 44.40.7. The act is
a general Roman one: Frontinus, Strat. 2.8.1-5 [V] (LacusCurtius) lists Servius Tullius (the men "fought so
furiously that they not only regained the standard, but also won the day"), Furius Agrippa ("pressed forward to
recapture the standard"), Quinctius Capitolinus, Camillus, and "Salvius the Pelignian did the same in the war with
Perseus".

Encoding: an order may carry `"standard_thrown": true`; with `standard_k` a charge under it does not falter at the
enemy (resolve_charges: p_falter 0, will to close 1). The Paelignians' order carries it, at the run. Before, their
charges on the Agema faltered at the hedge (hedge 2.5, p_falter 0.66-0.87, seed 1). `rush_k` (now latched when the
charge test passes or strikes home, until the body gives ground) lets the pikes strike the rushed body at full reach.

Results, Pydna 16 seeds on the pod (pace run in all three): base 88.2, standard_k 87.7, standard_k + rush_k 87.9;
Paelignian dead median 1.6% / 0.4-0.8% (noise; Livy's 4-10%). inv Pydna 1-4: 0. Only Pydna's order carries the flag.

Why the dead do not rise: the hedge's kill rate on a body among its points is low. Seed 1, the Agema on the
Paelignians at full reach: engaged 78, blow 0.015 per man-minute, pen 0.33 against the Paelignian shield and
armour; all five cohorts take ~27 casualties by 16:40 (~8 killed). Livy's 41-100 dead need 5-10x. That is the
phalangite's melee value against men inside the points, not the falter test; no source for a number yet.
