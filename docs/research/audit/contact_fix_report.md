# F2 / F3 / F12 contact counting: report

Patch: /tmp/claude-0/contact.diff (base b065ec0; not committed). Worktree removed.
Switches, both default 0, so the default build is unchanged. I checked this: Marathon seed 1 output is identical to HEAD.
- `contact_face_k`
  - 1: contact width = the shared boundary along the faces in contact (`Obb::face_contact`, the shorter of the two sides).
  - 2: also shares each face's length among its contacts in proportion to raw overlap. This does not depend on the order pairs are processed, and does not use x_contact_cap.
  - 3: also shares a fugitive's frontage among the bodies pursuing it (F12).
- `flank_once_k`
  - 1: removes these from casualties: flank_mult/rear_mult, the 1.15 shield-side factor, the x1.5 "surrounded" multiplier, pursuit's x(1+0.7/face), flank_mult and the x1.3 fear in overhang_wrap, and the 60 s breach relabel. The flank/rear exposure now divides the defenders who can face the threat (`engaged_men`). Crowding is kept.
  - 2: as 1, and also drops crowding (for A/B only).
- Snapshots carry a new `kw` field (contact widths per tick) for the geometry check.

## F3: which effects are real, and the one term kept for each
| real effect | source | the single term |
|---|---|---|
| fewer defenders can face the threat | Polybius 18.26.4 and 18.30.4 (phalanx cannot face about); BG 1.25 (legions face about in two divisions) | `engaged_men` flank/rear formula ÷ formation exposure |
| unshielded side exposed | Plutarch Aem. 20 ("armour gave no protection") | shield term of `protection` (flank 0.35, rear 0) |
| shock | du Picq ("contagion of fear"), flank_attack_break.md | morale.rs m_flank/m_rear (unchanged; combat no longer adds the x1.3 fear) |
| compression (not a flank reward) | Ammianus 31.13; compression_crush.md §4: attacker kill rate per man unchanged, only the defender's kill-back falls | `crowd` |

The rest double-count these effects and are removed behind the switch:
- flank_mult/rear_mult;
- the 1.15 factor;
- the x1.5 surrounded multiplier;
- the pursuit surrounded multiplier;
- the breach relabel (which cut ~20x and raised ~2.6x).

The breach's own -0.2 cohesion / -0.12 morale stays; it is the only breach shock.

## Geometry check (--snap, seed 1)
Engine width ÷ real overlap, where real = sampled normal-line overlap within 4 m inside to 3 m outside the face.

| battle | old: isolated pairs | old: per-face sum/union | new (k=2): isolated pairs | new: per-face sum/union | faces with sum > face length, old → new |
|---|---|---|---|---|---|
| Marathon | 9.7 | 11.8 | 0.96 | 0.80 | 51/611 → 0 |
| Cannae | 1.0 (p90 7.5) | 3.3 | 0.98 | 0.53 | 3540/11463 → 2 |
| Pydna | 1.67 | 3.1 | 1.00 | 0.98 | 3781 → 2 |
| Hastings | 7.4 | 6.0 | 1.00 | 0.83 | — |
| Agincourt | 9.4 | 6.6 | 1.02 | 0.94 | — |
| Austerlitz | — | 4.2 | — | 0.86 | — |
| Pharsalus | — | 6.0 | — | 0.93 | — |
| Zama | — | 5.5 | — | 0.93 | — |
| Waterloo | — | 3.8 | — | 0.80 | — |
| Hydaspes | — | 6.3 | — | 0.97 | — |

- Per-face sum/union below 1 means a stacked enemy face is the binding budget.
- The few faces left over length are rounding in the snapshots.

## A/B, pod, 4 seeds, whole suite (labels contact_*; tests/ unchanged)
| battle | base | F2 (k=2) | F2+F12 (k=3) | +F3 (fo=1) | +F3 no crowd (fo=2) |
|---|---|---|---|---|---|
| agincourt | 79.8 | -6.9 | -2.9 | -1.8 | -8.2 |
| austerlitz | 85.9 | -8.3 | -9.5 | -14.3 | -3.4 |
| cannae | 74.1 | +10.2 | -6.7 | -6.6 | -11.5 |
| cowpens | 80.6 | +0.1 | +0.6 | +1.6 | +1.6 |
| cynoscephalae | 76.0 | -6.9 | -2.6 | +2.4 | +9.9 |
| gaugamela | 77.2 | +4.9 | -5.0 | +7.1 | +2.1 |
| hastings | 70.4 | -10.6 | -7.0 | -3.6 | +4.3 |
| hydaspes | 81.8 | +3.4 | -7.3 | -0.3 | -2.5 |
| leuctra | 53.6 | +0.4 | +0.4 | -2.1 | -1.7 |
| marathon | 73.5 | -14.5 | -14.2 | -20.0 | -20.3 |
| pharsalus | 97.2 | -0.9 | -0.8 | -1.8 | -0.7 |
| pydna | 79.8 | -5.8 | -5.3 | -8.5 | -3.0 |
| thermopylae | 74.7 | -3.9 | +1.4 | +2.3 | +2.0 |
| waterloo | 70.3 | +0.3 | -1.6 | +0.0 | +1.0 |
| zama | 80.7 | +3.9 | +4.1 | +3.6 | +6.5 |
| **real-battle sum** | | **-34.6** | **-56.4** | **-42.0** | **-23.9** |

- F3 on top of F2+F12 is +14.4: unclear at 4 seeds (threshold ±24).
- fo=2 against fo=1 is about +18: also unclear.
- Staged podab runs (contact_abfo1, contact_abfo2) were queued but had not finished when this report was written. Read them with `podget.sh contact_abfo1_b4 contact_abfo1_v4` and the same for abfo2.

## Battles dropping by more than 5 points, and the compensation each relied on
- **Marathon (-14 to -20).**
  - The Persian wings now break at 99-131 min instead of 56-62 min (persian_breaks: 100% → 0-25%).
  - The firing hazarabam turn ~50° and meet the taxeis corner-on. The old projection counted 53 m of contact, 15.7× the real overlap on those bodies.
  - Persian morale drain from push+shock fell from 38-48% to 6-16%, because push_tick scales with share = w/width.
  - Bouts rose from 79-87 to 209-282.
  - The compensation is the overcount plus the F9 oblique boxes. hold_line_k=1 does not change it: 59.3 with or without it.
- **Hastings (-7/-10.6 with F2).**
  - breton_rout moves from 110 to 191 min.
  - Breton contacts were counted at 7.6× their real width, so the whole projected English front pressed every Breton body.
  - With F3 the drop is only -3.6.
- **Austerlitz (-8 to -14; very noisy).**
  - allies_break and left_wing_routs fall from 75% to 25%; pratzen_held fails.
  - Contacts were overcounted 3.5× (column assaults on lines, stacked bodies).
- **Cannae (-6.7, k=3 only; k=2 was +10.2).**
  - paullus_killed fails because leader risk scales with melee losses (the audit's "15× leader risk"; leader risk is another agent's scope).
  - With k=3, pursuit sharing (F12) cuts Carthaginian pursuit kills. Under F3, rear_taken drops from 75% to 25%.
- **Pydna (-5 to -8.5).**
  - agema_dies falls from 0.32 to 0.07 of the agema killed, and mac_losses falls too.
  - Maniples stacked against the phalanx had been counted 2.7× each. Killing the agema depended on that inflated melee, so this belongs to F1.
- **Agincourt (-6.9, k=2).** dalbret_killed fails: leader risk again.
- **Gaugamela and Hydaspes (k=3 only).** The loss ratio falls from 13.6 to 3.4 once pursuers share a fugitive's frontage. They were relying on unshared pursuers plus the pursuit ×10 (F1/F12).
- **Cynoscephalae (-6.9, k=2).** Recovers with F3: +2.4 / +9.9.

## Melee vs pursuit loss split
Local runs, seeds 1-2, mean casualties: fire / melee / pursuit.
- Snapshots: /tmp/claude-0/contact_scr/split2/<battle>_{base,f2,f23}_s{1,2}.jsonl
- Summaries: the matching .txt files; full table in /tmp/claude-0/contact_scr/split2.out
- Melee falls 2-5× everywhere. Engaged man-minutes fall about 4×: Zama 140k → 34k, Marathon 42k → 10k.
- Losers' losses are still 70-95% pursuit.

| battle | side | base | F2+F12 | F2+F12+F3 |
|---|---|---|---|---|
| Zama | Romans | 79/152/4202 | 88/30/1119 | 98/32/1146 |
| Zama | Carthaginians | 1033/164/6563 | — | 754/34/5239 |
| Marathon | Greeks | 85/6/236 | 200/2/55 | 211/1/76 |
| Marathon | Persians | 0/88/6412 | — | 0/30/3336 |
| Cannae | Romans | 544/276/13574 | — | 574/64/13223 |
| Cannae | Carthaginians | 1624/599/16473 | — | 1632/121/3420 |
| Pydna | Macedonians | 1378/198/7340 | — | 850/64/3898 |
| Pydna | Romans | 169/158/3320 | — | 114/60/1604 |
| Pharsalus | Caesarians | 1392/86/412 | — | 1303/26/586 |
| Hastings | English | 658/40/1119 | — | 702/20/3400 |
| Hastings | Normans | 132/46/195 | — | 106/27/2 |
| Agincourt | French | 1682/28/1816 | — | 1542/15/711 |
| Gaugamela | Persians | 392/198/24220 | — | 373/40/12368 |

## melee_mult needed (suggestion only; not tuned)
With F2+F3 the per-engaged-man rate stays about the same as before, roughly 0.0009/man-min at Zama.
- **Zama: Romans "more than 1,500" dead (Polybius 15.14).**
  - Melee gives about 30 casualties at melee_mult 0.1.
  - To reach 1,500 melee casualties: melee_mult ≈ 0.1 × 1500/30 ≈ 5.
  - To reach 1,500 dead at melee kill_frac 0.11: about 45. That says kill_frac 0.11 (Ilerda) must be revisited too (F10), not only melee_mult.
- **Marathon: 192 Greek dead (Herodotus 6.117).**
  - Melee gives about 1-2 casualties over about 10,000 engaged man-min.
  - About 192 casualties needs roughly ×100-190, i.e. melee_mult about 10-20 on a casualties basis. On a dead basis it is about 10× more.
  - Fire already gives the Greeks about 200 casualties.
- One melee_mult cannot hit both anchors. Calibration needs F1 (protection/pen at Marathon, contact time) and kill_frac. These figures are linear extrapolations that ignore earlier breaks.

## Recommendation
- Turn on contact_face_k=3 together with flank_once_k=1. Each mechanism is now correct, and the summed real-battle delta is -42 at 4 seeds; this drop is expected.
- Do F1 next: melee_mult, pursuit ×10 and armour, kill_frac.
- Leader risk (other agent) should key on losses near the leader, not the inflated melee totals.
- Marathon also needs F9: firing bodies should keep their line facing. hold_line_k does not cover it.
