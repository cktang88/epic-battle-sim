# press_k: compression killing (the crammed body slaughtered where it stands)

Patch: `/tmp/claude-0/crush.diff`. It is rebased onto main 0f62236; the only conflict was the debug-env list in lib.rs. The pod runs used the same code on e9bdbb5. Not committed. Worktrees removed.

There is one new switch, `press_k`, default 0. With it at 0 the code paths are unchanged: JB and JB+line_room_k at seed 1 gave the same output before and after the patch (Agincourt, Cannae). The only difference is a new zero `crush` column in the cause line.

JB = the joint bundle in the brief. I checked its values against morale_mechanisms_report.md (B1 and M) and line_engagement_report.md.

## Verdict
- **Do not adopt JB + line_room_k + press_k yet.**
  - Against JB at 4 seeds it scores **−82.7**, which is clearly WORSE (threshold ±24).
- **Almost all of that cost comes from line_room_k, not from press_k.**
  - line_room_k alone on JB: −89.2.
  - Adding press_k to it: +6.5.
- **press_k does fix the battle it was built for.** It restores Agincourt from 50.4 under line_room_k to 72.0 (JB 73.0).
- **It costs Pydna 15.5** (below).
- **Pharsalus (−22), Thermopylae (−19), Zama (−10) and Hydaspes (−9) are line_room_k losses.** Compression does not explain them (see "Missing" below).

## Mechanism (Tuning::press_k; combat.rs `press_phase`, `press_slack`, `press_friend`)
**State.** `packed` ∈ [0,1] is the share of the slack between the ranks that the press has closed up. The slack is (ranks−1)(rank_d − push_rank_min 0.45 m), the same slack push_coh_k uses. This state is the density term: rank spacing s = rank_d − packed·(rank_d − 0.45).

**What packs a body.** It grows only from physical inputs:
1. **Ground the loser of the shove is driven but cannot give.**
   - Its pressing rear or impassable ground (`room_behind`), or a body in the way (`clear_step`).
   - Driven by an intact pike hedge it is held at the points, so the input is ×(1−0.8·held), as for its disorder (Plut. Aem. 20).
   - Held on two faces it cannot slide away, so any drive packs it.
2. **A blow on the flank or rear of a body held on another face.**
   - This uses that pair's own push imbalance, because the body's front cannot answer it.
   - Sabin JRS 2000 p.15: flank and rear attacks "crowded the victims in on one another".
3. **A friend pressing on its back while the front is held.**
   - The friend counts only if it is marching or charging on, not standing in support.
   - It closes the files at its walking pace × (1 − its discipline), up to (1 − discipline).
   - These are the eager men who will not halt: Agincourt, "pressed forward by eager soldiers behind", compression_crush.md. Against them, the Roman lines held back (Polyb. 15.13-14; Sabin p.15).
   - Loose order neither presses nor is pressed: men slip between the files.
4. **Fugitives hemmed in by the enemy** (not by friends), running into the press.

**How it opens again.** Only as fast as the men have room to move: fugitives at their actual speed, which is about 0 when hemmed in. A formed body opens at a walk, and not at all while held on two faces or with no room behind.

**Effects.** All are formulas of `packed`:
- **Weapon use.** The share with room to strike is f = (s − s_min)/(rank_d − s_min) = 1 − packed.
  - Blows and shove are ×f. This **replaces** the constant `crowd` = 1/(1+0.6(faces−1)) of flank_once_k, and `crush_k`.
  - The shield's warding share of melee protection is ×f.
  - Body armour is unchanged.
- **The wounded cannot be passed back.**
  - Melee kill share is k + (1−k)·packed, where k is the existing armour-based melee_kill_k share.
  - Sources: the Agincourt heaps (Gesta c.13); men found suffocated at Cannae (Livy 22.51).
- **Compressive asphyxia**, a new `Cause::Crush` with killed share 1.
  - The front rank (the men against the obstacle) bears L = min(packed × 200 N × n, 6227 N). Here n is the friend's pressing ranks × (1−discipline) × (1−0.6·fatigue), or, for hemmed fugitives, their own ranks.
  - Sources: Fruin and NBS, 200 N per man sustained, pushes adding down a packed file; armour_breathing_press.md 2a,c.
  - Hazard is linear through Hopkins et al. 1993: 0 at the tolerated load (623 N, rising to 800 N with the share able to brace, 1−packed); 1/5 min at 1112 N; 1/0.25 min at 6227 N.
  - Breathing scales it by demand/capacity = (1 + fatigue_front) / (1 − 0.10·min(load_kg/35 kg, 1)). The 10% at a 35 kg harness is Askew et al. 2011 (armour_breathing_press.md 1d).
  - Formed ranks bracing on their feet transmit the shove only by the engine's diminishing depth law, which never reaches a crushing load. So a formed body's own ranks are not counted.
  - The (1 + fatigue) demand form is my judgement; the brief's research names fatigue as the larger effect but gives no number.
- **Fugitives cut down while packed in are killed in place** (Cause::Melee), in the share `packed`, not as pursuit.

**Duplicates removed when press_k = 1:**
- `crush_k` is ignored.
- The `crowd` constant is replaced, as above.
- `leth_k` loses its trap term (faces − 1) and its no-room distinction: every body is treated as having room.
- `collapse_k` loses its two-faces and no-room trap terms. With collapse_trap_min > 1 it does nothing, because the trapped are the press's.

New Tuning fields, all sourced in tuning.rs: `press_k`, `press_force_n` 200, `press_tol_n` 623, `press_tol_push_n` 800, `press_fatal_n` 1112, `press_fatal_min` 5, `press_acute_n` 6227, `press_acute_min` 0.25, `press_vent` 0.10, `press_harness_kg` 35. Debug output: `BSIM_DEBUG_PRESS="<name>"|"*"`.

## Pod A/B, 4 seeds (1-4), whole suite
Labels: crush_p2_b4 (JB), crush_room_v4, crush_p2_v4. Tests are unchanged except knights_vs_schiltron, which rose from 94.1 to 100.

| battle | JB | JB+room (Δ) | JB+room+press (Δ vs JB) | press effect | press v1 (earlier) |
|---|---|---|---|---|---|
| agincourt | 73.0 | 50.4 (−22.6) | 72.0 (−1.0) | +21.6 | 76.3 |
| austerlitz | 79.3 | 72.7 (−6.6) | 76.2 (−3.1) | +3.5 | 73.9 |
| cannae | 77.1 | 76.0 (−1.1) | 73.5 (−3.6) | −2.5 | 73.5 |
| cowpens | 79.1 | 78.8 | 75.3 (−3.8) | −3.5 | 76.8 |
| cynoscephalae | 69.1 | 67.1 | 74.3 (+5.2) | +7.2 | 73.2 |
| gaugamela | 74.3 | 77.0 | 73.5 (−0.8) | −3.5 | 72.6 |
| hastings | 61.7 | 62.4 | 64.2 (+2.5) | +1.8 | 64.0 |
| hydaspes | 89.1 | 81.3 (−7.8) | 80.2 (−8.9) | −1.1 | 79.2 |
| leuctra | 44.7 | 42.6 | 47.1 (+2.4) | +4.5 | 43.0 |
| marathon | 75.1 | 75.3 | 75.8 (+0.7) | +0.5 | 74.5 |
| pharsalus | 78.5 | 53.3 (−25.2) | 56.6 (−21.9) | +3.3 | 50.1 |
| pydna | 82.8 | 80.9 (−1.9) | 65.4 (−17.4) | −15.5 | 51.4 |
| thermopylae | 82.1 | 66.7 (−15.4) | 62.8 (−19.3) | −3.9 | 64.0 |
| waterloo | 66.4 | 66.6 | 62.6 (−3.8) | −4.0 | 64.1 |
| zama | 78.7 | 70.7 (−8.0) | 68.8 (−9.9) | −1.9 | 74.8 |
| **sum** | | **−89.2** | **−82.7 (WORSE)** | **+6.5** | −99.6 |

v1 was the first version, without the discipline gate, the hedge factor or the flank packing. It cost Pydna −31 because Roman maniples were packed by their own principes.

## Named battles (pod medians, 4 seeds: JB → JB+room → JB+room+press)
- **Cannae.**
  - Roman killed 0.301 → 0.241 → 0.264 (Livy 22.49: 0.752; band 0.6-0.85, failing in every variant).
  - Roman killed + captured 0.539 → 0.411 → 0.366.
  - Carthaginian losses now pass 100% (was 50%), and car_killed closeness rises from 0.24 to 0.64.
  - rom_army_breaks median: 5460 s → 8130 s → 7830 s; the variant passes 50% (JB 0%).
  - Losses by cause, Romans, mean of seeds 1-4 (local):
    - JB: melee 644, pursuit 10,765.
    - press: melee 592, **crush 7,003**, pursuit 6,277.
  - About half the encircled losses now fall in place. The rest are still pursuit, because the Roman army breaks (army_rule plus contagion, 37-65% of the drain) before the ring closes. Fugitives who are not yet hemmed in by the enemy are pursued.
- **Agincourt.**
  - French killed 0.111 → 0.021 → 0.067 (band 0.30-0.50).
  - French losses 0.285 → 0.093 → 0.140.
  - English losses 0.085 → 0.351 → 0.253.
  - en_win 75% → 0% → 50%; van_routs 0% → 0% → 75%; d'Albret killed 0% → 0% → 50%.
  - French by cause (local means): JB melee 127, pursuit 899. Press: melee 196, **crush 468**, pursuit 466.
  - The van is now crushed by its following battles: 12 ranks plus about 7 eager ranks behind, French discipline 0.35. It routs, as the sources have it.
- **Hydaspes.**
  - Indian killed 0.270 → 0.259 → **0.441** (band 0.32-0.68, pass 25% → 25% → 75%).
  - Macedonian killed 0.053 → 0.044 → 0.163, above the 0.01-0.07 band.
  - Indian by cause: JB melee 788, pursuit 14,327. Press: **melee 5,207, crush 4,385**, pursuit 4,930.
  - Here the split now puts the encircled losses in melee and crush, as asked.

## Battles more than 5 below JB, and what is missing
- **Pydna −17.4 (press −15.5).**
  - It leaned on the constant `crowd` divisor, which cut a phalanx block's blows and shove by 1/1.6 the moment it was touched on a second face. I checked this locally at 4 runs: restoring only that divisor gives 81.1; press as shipped gives 64.
  - Under press, the cut comes only as far as the block's files are actually crowded in, and the Romans win only 2 of 4 seeds (rom_win 50%).
  - Missing: the gap fight itself (Plut. Aem. 20, swords inside the points). The reach term ends the pike's advantage only for the pair on the entered flank. The whole block's front keeps its hedge while Romans are inside it.
  - Also, `push_bal_k` sums a flank shove against the frontal push as scalars, so a flanked phalanx rarely loses the shove. I added flank packing to work around this; it did not recover Pydna.
- **Pharsalus −21.9** (line_room_k −25.2, press +3.3). This comes from line_room_k.
  - Missing: the passage of lines and the relief of the front line. Bodies now stop behind the front line instead of entering the fight. This is a line_room_k issue, not compression.
  - The Pharsalus cohorts are not packed in the traces.
- **Thermopylae −19.3** (line_room_k −15.4, press −3.9). leonidas_killed fails.
  - The Greek block on the Kolonos is in Hold and wins the shove on each face, so it is not packed.
  - Missing: Hdt 7.225, "overwhelmed with missiles". This is fire at close range on a surrounded block that cannot reply, which is not a compression effect.
- **Zama −9.9** (line_room_k −8.0). Missing: relief of the hastati through the intervals by withdrawal and the closing of the second line (Polyb. 15.13-14). This is the same line_room_k issue as Pharsalus.
- **Hydaspes −8.9** (line_room_k −7.8, press −1.1). The killing is now right in kind (Indian dead in band 75%).
  - What falls is the Macedonian side: mac_losses 0.31, Macedonian killed 0.16.
  - Phalanx bodies hit on two faces by elephants and foot get packed, and their wounded take the packed kill share.
  - Missing: elephant trampling and panic of their own side (Arrian 5.17). It should crowd the Indians, not the phalanx, but in the engine elephants press on the phalanx's faces.

## Notes
- **Cannae's remaining gap (Roman killed 0.26 against 0.75) is morale, not combat.** The army breaks before encirclement (rom_army_breaks fails or comes early). An enclosed mass should not be handed a flight it cannot take; this is morale_mechanisms_report.md's open item.
- **Seed noise:** with 4 seeds, a difference of about 5 points on one battle is within noise.
