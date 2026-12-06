# Melee killing rate and the killing at the collapse (mc_, 2026-12-05)

Question (workstream brief): is the melee rate per engaged man right, and does the engine model the killing when a
pressed body breaks and its front ranks cannot get away? Base: origin/main 4950de2. All runs local (pod down),
`/tmp/claude-0/one.sh nice -n 10`, paired seeds.

## 1. Source: Krentz 1985, read

Krentz, "Casualties in Hoplite Battles", GRBS 26 (1985) 13-20. The Duke PDF is a scan with no text layer; it was
OCR'd with tesseract for this pass (earlier passes could not read it and marked its figures unverified). [V]:
- Table p. 19, eleven set hoplite battles 472-371 BC with both sides' figures: winners average ~5% dead, losers ~14%,
  W:L 1:2.9 (Potidaea 5/15.8%, Olpae 5/16.7, Solygea 2.5/12.1, Delium 7.1/14.3, Mantinea 3.3/13.8, Syracuse 415
  2/5.2, Naryx 8.3/16.7, Nemea 4.9/11.7, Coronea 1.7/3, Leuctra 5/10, Acragas 10/20).
- p. 18: "The defeated army rarely lost more than 20%: typical is 10-20%, the average approximately 14%. The winning
  side never lost more than 10%: typical is 3-10%, the average approximately 5%." Casualties light "unless and until
  one side retreated" (p. 13, the consensus he tests and confirms for the losers).
- p. 20: the Greeks "did not usually pursue far once a battle was decided" (Thuc. 5.73.4), so the losers' losses,
  "while twice or three times as heavy as those of the winners, were rarely more than a fifth".

So the loser's excess over the winner, ~9% of the army, falls at the break and in a short chase, not in a long
pursuit. Hoplites stood eight deep as the norm (Thuc. 5.68.3; 6.67.1).

## 2. Where the engine kills (BSIM_DEBUG_CAS, seed 1, on-map casualties by cause and victim state)

| battle, loser | on-map killed by cause | loser killed (sim, 4 seeds) | band |
|---|---|---|---|
| Leuctra, Spartan side | melee (formed) 177, pursuit 7 | 0.33 side, almost all off-map horse pursuit of the allies | 0.08-0.12 |
| Marathon, Persians | melee 286, pursuit 217, crush 86 | 0.105 | 0.22-0.30 |
| Pydna, Macedonians | crush 615, pursuit 508, fire 332, melee 309 | 0.367 (the rest off-map) | 0.55-0.85 |

No killing happens at the moment a body breaks in hand contact: `collapse_k` is 0 (and with press_k on keeps only a
lump proportional to the whole body), so a broken foot body turns and runs, and foot pursuing foot catches few. The
loser's dead come from horse pursuit (off-map pool) where there is horse, and are short where there is not:
losers' dead are below band at Agincourt (0.14 vs 0.3-0.5), Cannae (0.37 vs 0.6-0.85), Marathon, Pharsalus, Pydna,
Thermopylae and Hastings.

The melee rate per engaged man (melee_mult 1.95, melee_rate_report.md) is derived from the winners' ~5% over 2-3 h
(Krentz p. 18, now read, confirms the 5% and the 3-10% spread) and is not changed here. Note: hoplite winners in the
sim lose less than Krentz's 5% (Leuctra Boeotians 0.006, Marathon Greeks 0.006 vs 0.012-0.03): hoplite battles were
shorter than the 150 min the rate assumes, which would argue a higher hoplite rate; not acted on (one rate for all
eras, Roman/medieval winners already at or above band: Pydna 0.018 vs 0.002-0.005, Cynoscephalae 0.066 vs
0.019-0.032).

## 3. Mechanism: `collapse_file_k` (engine, default 0)

combat.rs `collapse_files`, called from `collapse_hit` at each new rout (morale.rs). When a foot body breaks within
5 m of formed enemy foot, the men cut down are a number per file in contact, not a share of the whole body: the
fighting ranks face the enemy at a spear's length and cannot get clear; the rear ranks, with room, run first.
- dead per file = `collapse_file_dead` 0.72 = Krentz's excess 0.09 x 8 deep (Thuc. 5.68.3);
- casualties = dead / 0.45 (the engine's kill share for men cut down from behind, Cause::Pursuit), capped at the
  files' fighting ranks (melee_ranks) and booked to the front band as Melee killed at 0.45 (no prisoners taken in the
  line of contact while the fight goes on);
- files in contact = width of formed enemy foot within 5 m / file_w, capped at the body's width;
- a contact held at the points of an intact longer-weapon hedge does not count (held_off, as for leth_k: Pydna,
  Livy 44.42.8 "not more than 100" Romans fell);
- horse does not count (broken horse rides clear; horse cutting down running foot is pursuit_cas);
- x steel_k when both sides carry firearms (steel seldom crossed).

Default 0: `battlesim eval` 15 battles x seeds 1-4 `--json` byte-identical to 4950de2.

## 4. Results so far (variant `{"collapse_file_k":1}`)

15 x 4 seeds 1-4: sum -7.7 (thr 40), neutral. Per battle: Agincourt -1.5, Austerlitz +1.1, Cannae +1.4, Cowpens -0.8,
Cynoscephalae -3.9, Gaugamela -0.6, Hastings -1.3, Hydaspes +0.5, Leuctra -3.4 (Spartan win 1/4), Marathon -1.1,
Pharsalus +0.2, Pydna -0.5, Thermopylae -1.2, Waterloo +1.8, Zama +1.7.

## 5. Gate (local, seeds 1-24, base 4950de2 binary vs 067735b binary with `{"collapse_file_k":1}`)

**15 x 24: sum +2.5 (threshold 16), not worse.**

| battle | base | collapse_file_k 1 | delta | winners base -> variant |
|---|---|---|---|---|
| Agincourt | 81.3 | 81.2 | -0.1 | en 18 fr 6 -> en 19 fr 5 |
| Austerlitz | 66.4 | 66.8 | +0.4 | fr 23 -> fr 23 |
| Cannae | 65.7 | 66.8 | +1.1 | car 24 -> 24 |
| Cowpens | 63.4 | 62.3 | -1.1 | us 22 -> 22 |
| Cynoscephalae | 70.5 | 70.2 | -0.3 | rom 17 -> 21 |
| Gaugamela | 77.4 | 77.5 | +0.1 | mac 24 -> 24 |
| Hastings | 59.4 | 59.8 | +0.4 | nm 17 -> 21 |
| Hydaspes | 70.7 | 71.9 | +1.2 | mac 23 -> 24 |
| Leuctra | 68.6 | 69.5 | +0.8 | boeotian 20 -> 20 |
| Marathon | 79.5 | 79.5 | +0.0 | greek 24 -> 24 |
| Pharsalus | 80.6 | 80.0 | -0.6 | cae 22 -> 21 |
| Pydna | 77.2 | 76.7 | -0.5 | rom 24 -> 24 |
| Thermopylae | 73.5 | 73.8 | +0.3 | persian 21 -> 22 |
| Waterloo | 76.2 | 77.5 | +1.4 | al 24 -> 24 |
| Zama | 77.1 | 76.3 | -0.7 | rom 24 -> 24 |

No battle loses more than seed noise (largest -1.1, Cowpens). The historical winner wins more often at Hastings and
Cynoscephalae. Leuctra's Spartan wins (4 of 24 in both) come from the Boeotian army breaking after Epaminondas is
killed in the column's front (s4, 14:32): the leader hazard, present in the base too (seed0 9 chunk).

`battlesim inv` 15 x seeds 1-4 with the switch on: all counts 0 (friend_ovl, xcross, enemy_in, fug_in, stuck,
teleport/cap, leader).

**Realism audit** (scripts/analysis/realism_audit.py, 120 s snaps, seeds 1-2, sums over 15 battles):
face3_pct 292.8 -> 285.8, idle_off 6.42 -> 5.20, drift_idle 0.22 -> 0.21, spread 234.8 -> 227.0, rout_thru 0.04 ->
0.01, overlap/xcross 0 -> 0; **holes 15.29 -> 16.29 (worse)**. The holes rise is at Waterloo (2.40/2.63 ->
3.86/3.53; seeds 3-4 3.11/3.71 -> 3.84/3.98) and Austerlitz (s2 1.90 -> 2.81; s3-4 1.38/1.41 -> 2.28/2.10), where
the mechanism adds only 2-11 men a break (steel_k 0.05, ~45 events at Waterloo s3), while the ancient battles
improve (Pharsalus 3.60 -> 2.17, Hastings 1.38 -> 0.54, Cynoscephalae 3.00 -> 2.77). Not traced further: the small
musket-era lumps reach the line through the loss and fear terms of morale, not geometry; the mechanism is
consistent with steel_k but its musket-era share is not separately sourced.

**Formation audit** (formation_audit.py, seeds 1-2): fault share FAR 0.141 -> 0.168, CLUTTERED 0.088 -> 0.093,
MISFACED 0.034 -> 0.032. Men-weighted; the FAR rise is Austerlitz (0.265 -> 0.340); per battle FAR falls in 8
(Thermopylae 0.142 -> 0.017, Pydna 0.090 -> 0.017, Leuctra 0.191 -> 0.122, Hastings 0.069 -> 0.035) and rises in 5.

**Not flipped.** The A/B passes, inv is 0, but holes and the formation FAR share are worse (Waterloo, Austerlitz),
and the default line is less than 3 days old (the landing guard). The flip is parked:
/tmp/claude-0/dpm/melee_collapse_flip.patch (tuning.rs `collapse_file_k: 0.0` -> `1.0`).

## 6. Casualty bands, 24 seeds (mean of the 4-seed medians; base -> collapse_file_k 1)

| battle | checkpoint | band | base | variant |
|---|---|---|---|---|
| Leuctra | spartiates_dead | 0.50-0.65 | 0.375 | 0.456 |
| Leuctra | lacedaemonian_wing_dead | 0.36-0.50 | 0.368 | 0.437 |
| Leuctra | spartan_allies_dead | 0-0.04 | 0.193 | 0.212 |
| Leuctra | boeotian_side_dead | 0.005-0.05 | 0.010 | 0.024 |
| Marathon | mar_pers_killed | 0.22-0.30 | 0.065 | 0.121 |
| Marathon | persian_losses | 0.22-0.60 | 0.182 | 0.299 |
| Hastings | en_losses (killed) | 0.38-0.70 | 0.157 | 0.223 |
| Hastings | nm_losses (killed) | 0.10-0.30 | 0.049 | 0.069 |
| Pharsalus | pom_killed | 6,000-15,000 | 4,855 | 5,995 |
| Cynoscephalae | cyn_mac_killed | 0.25-0.36 | 0.371 | 0.341 |
| Cynoscephalae | cyn_rom_killed | 0.019-0.032 | 0.106 | 0.093 |
| Hydaspes | hyd_mac_killed | 0.01-0.07 | 0.007 | 0.013 |
| Zama | zm_rom_killed | 0.02-0.08 | 0.022 | 0.033 |
| Pydna | pyd_mac_killed | 0.55-0.85 | 0.367 | 0.357 |
| Cannae | rom_killed_livy | 0.60-0.85 | 0.400 | 0.397 |
| Thermopylae | spartans_killed | 0.90-1.00 | 0.429 | 0.395 |
| Agincourt | fr_killed_total | 0.30-0.50 | 0.136 | 0.130 |
| Cowpens | cp_br_killed | 0.08-0.11 | 0.108 | 0.142 |

Moved into or toward the band: Spartiates, the Lacedaemonian wing, Marathon's Persians, Hastings both sides,
Pharsalus, Cynoscephalae Macedonians, Hydaspes Macedonians. Unchanged where the loser's dead are not a break in
contact: Cannae and Thermopylae (encircled bodies that do not rout but are destroyed where they stand: press_k and
the surrender/pursuit owners), Agincourt (the French van packed, press_k), Pydna (the phalanx broken by the
Romans in its gaps, then the off-map pursuit). Cowpens British killed rises above band (horse excluded and steel_k
between muskets, so through the battle's course, not the lump; not traced).

## 7. The per-engaged-man rate

Krentz's table confirms the 5% winners' figure and its spread (3-10%) used for melee_mult (tuning.rs). The engine's
hoplite winners lose less than that (Leuctra Boeotians 0.010, Marathon Greeks 0.006 vs 0.012-0.03), which a shorter
hoplite fight (one rate for 150 min) would explain; Roman and Norman winners are at or above band (Pydna 0.015 vs
0.002-0.005, Cynoscephalae 0.106 vs 0.019-0.032, Pharsalus 1,510 vs 200-1,200). No single change to the rate moves
all of these toward their bands, so it is left as it is. The Leuctra Spartiate deficit after this switch (0.456 vs
0.50-0.65) is the fight about the king before the break (13.5 of circ_leuctra_report.md), not the rate per man.

## 8. Cowpens loss-drain morale (second item of the brief)

Not taken on: the 7th Foot company that breaks first loses 24 of 85 (28%) in about five minutes of fire from front
and flank (circ_cowpens_report.md, deep pass) and routs; no source read says regulars stood longer under that, so
the evidence does not show the drain is wrong. American killed 0.029 vs 0.008-0.016 is fire's killed share 0.25
(Napoleonic aggregate 1:2.5-3, loser_wounded.md 2) against Cowpens' own 25 killed : 124 wounded (0.17) and a total
loss already near the top of its band (0.12 vs max 0.15): an era/battle killed share, not the morale drain. Open.

## Re-test on the lattice engine (lull_, 2026-12-06)

On main 2493b17/bca0414 (lattice_k 3 on) Hastings' wall no longer breaks in the median; its points are lost because
the Normans do not win and both sides' dead are far below their bands. collapse_file_k 1, 8 seeds (bca0414): Hastings
66.5 -> 68.8 (Normans 4 -> 5/8), Waterloo 82.4 -> 82.9, Austerlitz 76.7 -> 77.5, Leuctra 73.6 -> 77.3, Marathon 84.5 ->
84.8. Audits s1-2 on 326322f: holes 18.57 -> 18.89, FAR 0.124 -> 0.133, the rise in FAR mostly Thermopylae (0.158 ->
0.326): Persian archers on an attack order on a place (1450,356) standing idle 430-510 m from Greeks still in melee,
because obj_taken_k required the parent's own order to be Attack and their parent, the army root, holds. Fixed as
obj_taken_k 2 (6cca774, at 1).

Gate, collapse_file_k 1 + obj_taken_k 2 against base, frozen 6cca774, 15 x 24 local (six 4-seed chunks):

```
agincourt        83.3 ->   81.1 (-2.2) chunks 6
austerlitz       76.9 ->   77.8 (+0.9) chunks 6
cannae           75.3 ->   76.2 (+0.9) chunks 6
cowpens          68.2 ->   67.2 (-1.0) chunks 6
cynoscephalae    79.5 ->   78.3 (-1.2) chunks 6
gaugamela        83.0 ->   82.3 (-0.7) chunks 6
hastings         66.4 ->   66.8 (+0.4) chunks 6
hydaspes         75.3 ->   74.8 (-0.5) chunks 6
leuctra          74.0 ->   76.3 (+2.3) chunks 6
marathon         84.3 ->   85.2 (+0.9) chunks 6
pharsalus        84.4 ->   81.2 (-3.1) chunks 6
pydna            83.2 ->   83.3 (+0.1) chunks 6
thermopylae      86.0 ->   88.2 (+2.2) chunks 6
waterloo         81.9 ->   81.9 (+0.0) chunks 6
zama             80.0 ->   80.4 (+0.5) chunks 6
sum -0.5
```
Not WORSE (threshold 16). inv 0 on 15 x 1-4. Realism audit (s1-2) better: overlap 151 -> 145, holes 18.57 -> 18.46,
rout_thru 0.35 -> 0.09 (face3 293 -> 298). Formation FAR 0.124 -> 0.130: Thermopylae 0.158 -> 0.062, Waterloo, Pydna,
Hydaspes down; Marathon 0.031 -> 0.162 (sup_hold, taxeis halted behind friends), Cynoscephalae 0.108 -> 0.140
(sup_hold), Austerlitz 0.229 -> 0.257, Hastings 0.015 -> 0.069 (Hold-order bodies). Not flipped; flip parked
(/tmp/claude-0/dpm/lull_flip_collapse_objtaken.patch).
