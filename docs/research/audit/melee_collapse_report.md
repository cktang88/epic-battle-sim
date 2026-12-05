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
Pharsalus +0.2, Pydna -0.5, Thermopylae -1.2, Waterloo +1.8, Zama +1.7. Gate (24 seeds, inv, audits): section 5.
