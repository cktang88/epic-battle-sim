# Compensation inventory: per-battle and per-side numeric knobs in scenarios/*.json

Base: main 212a429, rebased onto 292a7a2. Scope: the 15 training scenarios in `scenarios/*.json` (not `scenarios/tests/`, not
`heldout/`). Every numeric value a scenario sets per battle, per side or per unit group that is not geometry
(positions, facings, men, counts, ranks) was extracted with a script
(`/tmp/claude-0/cmp_tools/inv.py`, `unit_table.py`) and checked against the battle's research note
(`docs/research/conduct/<battle>.md`), the scenario's own `note` fields and the git history.

**Verdicts.**
- **sourced**: the value, or the property it encodes, is cited (a passage or a research note grading it [S]/[V]/[H]).
- **derivable**: no citation for the number, but it is a class value a sourced formula or rule over the unit's
  composition, troop type, training or doctrine could produce, and it is set consistently (one value per
  class, not per battle). These are inputs, not outcome knobs. Where the engine has no such formula yet, the
  row says so.
- **compensation**: set per battle, without a source, in a direction that produces the historical outcome or
  hides a wrong mechanism; or contradicted by the battle's own research note.
- **unsourced**: neither cited nor derivable, but with no sign that it fits the outcome (kept apart so the
  compensation count is not padded).

## Summary

| class of knob | count | sourced | derivable | unsourced | compensation |
|---|---|---|---|---|---|
| side `army_break` | 30 | 0 | 0 | 0 | **30** (see 1) |
| side `reputation` | 4 | 2 | 0 | 2 | 0 |
| side `reserve_men` / `no_retreat` | 2 | 2 | 0 | 0 | 0 |
| unit-group `quality` / `discipline` / `ammo` / `fatigue` overrides (group-rows) | 779 | 32 | 656 | 16 | **75** |
| command and unit-group `experience` / `motivation` / `rest` | 979 | 0 | 907 ([D] design values from the conduct notes) | 0 | **72** (Cannae Gauls, experience and motivation x 36, see 3) |
| leader personality traits (up to 7 per leader, 392 leaders) | 2,544 | 0 | 2,451 ([D] from the sources' character sketches) | **93** (`aggression 0.58` filler, see 4) | 0 |
| script `when` thresholds (routed frac, enemy_near dist, fatigue_above, ammo_below) | 172 | 5 (Agincourt arrows spent, Thermopylae zone) | 53 (`enemy_near`) | 0 | **~110**: 80 `routed` fractions tuned to a count that took casualties for flight, 8 dead triggers (see 5); 48 re-derived |
| scenario `tuning` blocks, unit `morale` overrides | 0 | | | | |

No scenario carries a `tuning` block, and no unit group overrides `morale` (every body's starting morale
comes from the formula in world.rs: 0.55 + 0.3 q + 0.12 experience + 0.12 motivation - 0.12 (1 - rest)).
That leaves four places where outcomes were fitted by hand: the army-break fractions, the script trigger
fractions, the stiffened Cannae centre, and the archery magazine at Hastings.

### Worst compensations

1. **`army_break`, all 30 sides.** A per-side break fraction is the outcome written into the data. The
   default (0.45) has no source either (rates_audit.md M53: "30% VERY LOW, no citation"). The values were
   chosen battle by battle: the Cannae research note says it in so many words ("Use 0.8 to keep the break
   from ending the battle before the encirclement finishes", conduct/cannae.md 6.1). The worst:
   - **Cannae 0.97 / 0.90**: neither army can break. It hides that the engine lets an enclosed army withdraw.
   - **Thermopylae Greek 0.90, Hastings English 0.85**: replaced in part by `no_retreat` for Thermopylae
     (sourced, Hdt 7.220-225); Hastings has no such source.
   - **Pharsalus Pompeian 0.50**: with Pompey gone the chief's resolve falls to 0.6, so the effective break is
     0.30 of the whole army. It ended the battle before Caesar's losses could show: Caesar was losing
     2,800-4,300 killed against a sourced 200-1,200 (jb_adoption_report.md).
   - **Gaugamela 0.40 / 0.70**: the Persian army is given 0.70 where its research note proposes the default
     0.45 (conduct/gaugamela.md 6), so the Persian wings fight on after the centre has gone.
2. **Cannae Gallic companies (36 groups): quality 0.72, discipline 0.65, experience 0.7, motivation 0.3**,
   against the library `gallic_warrior` 0.6 / 0.45 and the research note's experience 0.5, motivation
   -0.1..0.2 ("the Gauls are less reliable", conduct/cannae.md 2.3). The Gauls are made better than the Iberian
   veterans beside them (0.7 / 0.6), so the thin crescent holds long enough for the envelopment.
3. **Hastings Norman archers `ammo` 3.0** (3 loads of 40 arrows a man, no source): stands in for resupply from
   the carts. Already replaced by the `resupply` switch with a sourced quiver of 24 (combat_realism_report.md 3).
4. **The `routed` script triggers (80 uses) and the dead triggers.** Every `routed` fraction was set against a
   count that took casualties for flight (bug hunt morale.md 3), and eight triggers can never fire (Cannae's
   Libyans wheeling in, Pharsalus' second and third lines on fatigue > 0.5/0.6). Cannae's Libyans are then never
   ordered in, and the encirclement is left to initiative. 48 entries re-derived (section 5).
5. **Austerlitz Imperial Guard grenadiers set below the library Old Guard** (0.82/0.82 against 0.93/0.92) with no
   note: unsourced; probably a damper on an over-strong Guard, not proven.

A consistency gap, not a compensation: Cynoscephalae and Pydna raise veteran hastati to quality 0.7, but
Caesar's Gallic veterans at Pharsalus (experience 0.95) keep the library 0.55, the same quality as
Pompey's raw Syrian legions (experience 0.35). Quality is what melee power reads; experience mostly feeds
morale. The engine has no formula from experience and training to quality, so each scenario decides by hand.
This is part of why Caesar loses the frontal exchange (jb_adoption_report.md, Pharsalus), and should be
settled by a sourced rule (Sabin JRS 2000 on veteran and raw legions; Goldsworthy 1996) in the unit
library, not per battle.

## 1. Per-side knobs

`army_break` is the share of the side's value-weighted men lost or fleeing at which its army breaks (old rule,
`army_rule` 0), multiplied by the chief's resolve (0.85 + 0.3 courage, 0.6 with the chief gone). "Note"
is what the battle's research note proposes. "Rule thr" is the threshold the derived army rule
(`army_rule`, morale.rs `army_phase`) gives the same side with the whole army committed and fresh:
0.40 x resolve, raised by any intact reserve (morale_mechanisms_report.md 3). No per-side number enters it.

| battle | side | army_break | note's value | source | verdict | rule thr |
|---|---|---|---|---|---|---|
| Agincourt | English | 0.60 | none | none | compensation | 0.45 |
| Agincourt | French | 0.75 | none | none | compensation | 0.44 |
| Austerlitz | French | 0.50 | none | none | compensation | 0.45 |
| Austerlitz | Allies | 0.65 | none | none | compensation | 0.44 |
| Cannae | Romans | **0.97** | 0.8 "to keep the break from ending the battle before the encirclement finishes" | outcome, stated | compensation | 0.40 |
| Cannae | Carthaginians | **0.90** | 0.45 | none | compensation | 0.45 |
| Cowpens | Americans | 0.50 | "not sourced" | none | compensation | 0.45 |
| Cowpens | British | 0.45 | "not sourced" | none | compensation (default) | 0.44 |
| Cynoscephalae | Macedonians | 0.50 | none | none | compensation | 0.44 |
| Cynoscephalae | Romans | 0.45 | none | none | compensation (default) | 0.44 |
| Gaugamela | Macedonians | 0.40 | 0.35 [E] | none | compensation | 0.46 |
| Gaugamela | Persians | **0.70** | 0.45, 0.30 for the centre after Darius flees [E] | none | compensation | 0.36 |
| Hastings | English | **0.85** | none | none | compensation | 0.45 |
| Hastings | Normans | 0.70 | none | none | compensation | 0.45 |
| Hydaspes | Macedonians | 0.55 | 0.30 [E] | none | compensation | 0.46 |
| Hydaspes | Indians | 0.55 | 0.45 | none | compensation | 0.44 |
| Leuctra | Boeotians | 0.50 | none | none | compensation | 0.45 |
| Leuctra | Lacedaemonians | 0.45 | none (the break itself is Xen. 6.4.14) | none | compensation (default) | 0.45 |
| Marathon | Athenians | 0.60 | 0.45 [D] | none | compensation | 0.44 |
| Marathon | Persians | 0.65 | 0.40 [D] "fleet offers an exit" | none | compensation | 0.41 |
| Pharsalus | Caesarians | 0.65 | none | none | compensation | 0.45 |
| Pharsalus | Pompeians | 0.50 (0.30 effective once Pompey leaves) | "before 12:30" (timing only) | none | compensation | 0.42 |
| Pydna | Macedonians | 0.50 | none | none | compensation | 0.36 |
| Pydna | Romans | 0.45 | none | none | compensation (default) | 0.44 |
| Thermopylae | Greeks | **0.90** | 0.55 [D] | none; `no_retreat` now carries Hdt 7.220-225 | compensation | no general retreat (`no_retreat`) |
| Thermopylae | Persians | 0.70 | 0.45 [D] | none; `reserve_men` carries the off-map host | compensation | 0.42, raised by reserve_men |
| Waterloo | French | 0.50 | none | none | compensation | 0.44 |
| Waterloo | Allies | 0.60 | none | none | compensation | 0.45 |
| Zama | Romans | 0.70 | 0.45 | none | compensation | 0.44 |
| Zama | Carthaginians | 0.75 | 0.45 | none | compensation | 0.44 |

The four sides left at the default 0.45 are compensations too: the default is a constant with no source, and
leaving it is as much a choice as changing it. Can a formula produce these numbers? Not per side. The sourced
statements on army collapse (morale_cohesion.md 8, after Dupuy; Clausewitz, On War IV.4 and IV.9) are about the
**committed line** (25-40% of front-line units broken within an hour, lower when exhausted) and about the
**fresh reserve** left to the general. They say nothing about a share of the whole army. Krentz (1985) and Sabin
(JRS 2000) give the losses of victor and vanquished (hoplite victors about 5%, vanquished about 14%; Roman
losers often 10-20% and more), and those are losses at the end, mostly taken in flight after the break. They
cannot be inverted into a break threshold. The derived replacement is therefore the committed-line rule,
which already exists as `army_rule` (see compensation_report.md for the A/B on the current defaults).

Other per-side knobs:

| battle | side | knob | value | source | verdict |
|---|---|---|---|---|---|
| Leuctra | Lacedaemonians | reputation | 0.3 | Spartan reputation before Leuctra (Xen. 6.4.15-16; Plut. Pel. 23) | sourced |
| Leuctra | Boeotians | reputation | 0.0 | set to zero explicitly | sourced (null) |
| Thermopylae | Greeks | reputation | 0.2 | the Spartans' fame (Hdt 7.208-209, Demaratus) supports it; note proposes 0.4 [D]; number not cited | unsourced |
| Pharsalus | Caesarians | reputation | 0.1 | no note | unsourced |
| Thermopylae | Greeks | no_retreat | true | Hdt 7.220-223, 7.225 (in `no_retreat_note`) | sourced |
| Thermopylae | Persians | reserve_men | 74,000 | conduct/thermopylae.md, Hdt 7.223 (in `reserve_note`) | sourced |

## 2. Unit-group overrides of the library values

One row per (battle, side, unit type, field). "lib" is the unit library's value the override replaces; "n" is
the number of unit groups carrying it; "example" names one. Most overrides grade named contingents
(Guards, militia, picked corps, levies) against their library type: they are class values a composition rule
could produce, so they are **derivable**, though the engine has no such rule and the values are [D] judgments.

| battle | side | type | field | value(s) | lib | n | example | verdict | basis |
|---|---|---|---|---|---|---|---|---|---|
| agincourt | en | english_longbowman | ammo | 0.75 |  | 4 | Archers (left wing) x5 | derivable | arrows a man carried: one war sheaf of 24 plus a second from the carts before the fight (conduct/agincourt.md 5.2 [L]); 0.75 of the weapon load is in that range, no explicit citation |
| agincourt | fr | french_man_at_arms | discipline | 0.35 | 0.35 | 2 | Vanguard (Constable's battle) x6 | sourced | equals the library value (a no-op) |
| austerlitz | al | austrian_line | quality | 0.62, 0.7 | 0.5 | 2 | Austrian Jager bn x1 | derivable | jager battalions given light-infantry class [D] |
| austerlitz | al | cuirassier | discipline | 0.6 | 0.62 | 3 | Kaiser Cuirassiers x1 | derivable | named regiments (Carabiniers, Guard Grenadiers a Cheval; Austrian Kaiser cuirassiers) graded by reputation [D] |
| austerlitz | al | cuirassier | quality | 0.72 | 0.82 | 3 | Kaiser Cuirassiers x1 | derivable | named regiments (Carabiniers, Guard Grenadiers a Cheval; Austrian Kaiser cuirassiers) graded by reputation [D] |
| austerlitz | al | foot_art_6 | quality | 0.82 | 0.7 | 1 | Guard foot battery x1 | derivable | artillery class: "best among the Coalition, no better than the French" (conduct/austerlitz.md 3) [S] |
| austerlitz | al | horse_art | quality | 0.82 | 0.8 | 1 | Guard horse battery x1 | derivable | artillery class [S] |
| austerlitz | al | lancer | quality | 0.75 | 0.78 | 1 | Guard Uhlans x1 | derivable | Russian Guard Uhlans [D] |
| austerlitz | al | light_cav | discipline | 0.65 | 0.55 | 1 | Guard Hussars x1 | derivable | per-regiment class: Guard Chasseurs/Mamelukes, Cossacks, Guard Hussars [D] |
| austerlitz | al | light_cav | quality | 0.55, 0.6, 0.7, 0.8 | 0.68 | 4 | O'Reilly Chevauxlegers x1 | derivable | per-regiment class: Guard Chasseurs/Mamelukes, Cossacks, Guard Hussars [D] |
| austerlitz | fr | cuirassier | discipline | 0.78 | 0.62 | 1 | Guard Grenadiers a Cheval x1 | derivable | named regiments (Carabiniers, Guard Grenadiers a Cheval; Austrian Kaiser cuirassiers) graded by reputation [D] |
| austerlitz | fr | cuirassier | quality | 0.8, 0.88, 0.9 | 0.82 | 11 | Guard Grenadiers a Cheval x1 | derivable | named regiments (Carabiniers, Guard Grenadiers a Cheval; Austrian Kaiser cuirassiers) graded by reputation [D] |
| austerlitz | fr | dragoon | fatigue | 0.4 |  | 4 | Bourcier dragoon regt 1 x1 | derivable | Davout III Corps forced march Vienna-Raigern, ~110 km in 48 h (conduct/austerlitz.md); a physio formula over march distance could produce it, today a constant |
| austerlitz | fr | dragoon | quality | 0.8 | 0.68 | 9 | Bourcier dragoon regt 1 x1 | derivable | Bourcier dragoons [D] |
| austerlitz | fr | foot_art_6 | fatigue | 0.5 |  | 2 | III Corps battery 1 x1 | derivable | artillery class: "best among the Coalition, no better than the French" (conduct/austerlitz.md 3) [S] |
| austerlitz | fr | foot_art_6 | quality | 0.8 | 0.7 | 9 | IV Corps battery 3 (St-Hilaire) x1 | derivable | artillery class: "best among the Coalition, no better than the French" (conduct/austerlitz.md 3) [S] |
| austerlitz | fr | foot_art_9 | quality | 0.8 | 0.72 | 3 | IV Corps battery 1 (Vandamme) x1 | derivable | artillery class: "best among the Coalition, no better than the French" (conduct/austerlitz.md 3) [S] |
| austerlitz | fr | fr_light | discipline | 0.7 | 0.62 | 5 | Corsican tirailleurs x1 | derivable | as fr_line [D] |
| austerlitz | fr | fr_light | quality | 0.72 | 0.68 | 5 | Corsican tirailleurs x1 | derivable | as fr_line [D] |
| austerlitz | fr | fr_line | discipline | 0.7 | 0.6 | 100 | 10e Legere 1/3 x1 | derivable | 1805 Grande Armee line after two years of drill in the Boulogne camps; one value for all 100 battalions, so it is a training class, not a per-battle fit [D] |
| austerlitz | fr | fr_line | fatigue | 0.5, 0.55 |  | 18 | 15e Legere 1/2 x1 | derivable | 1805 Grande Armee line after two years of drill in the Boulogne camps; one value for all 100 battalions, so it is a training class, not a per-battle fit [D] |
| austerlitz | fr | fr_line | quality | 0.72 | 0.62 | 100 | 10e Legere 1/3 x1 | derivable | 1805 Grande Armee line after two years of drill in the Boulogne camps; one value for all 100 battalions, so it is a training class, not a per-battle fit [D] |
| austerlitz | fr | fr_old_guard | discipline | 0.82 | 0.92 | 8 | Grenadier bn 1 x1 | unsourced | Imperial Guard grenadiers set BELOW the library Old Guard (0.82/0.82 vs 0.93/0.92) with no note; 1805 Guard was the same corps [U] |
| austerlitz | fr | fr_old_guard | quality | 0.82 | 0.93 | 8 | Grenadier bn 1 x1 | unsourced | Imperial Guard grenadiers set BELOW the library Old Guard (0.82/0.82 vs 0.93/0.92) with no note; 1805 Guard was the same corps [U] |
| austerlitz | fr | horse_art | fatigue | 0.5 |  | 1 | III Corps horse battery x1 | derivable | artillery class [S] |
| austerlitz | fr | horse_art | quality | 0.8 | 0.8 | 4 | III Corps horse battery x1 | derivable | artillery class [S] |
| austerlitz | fr | light_cav | discipline | 0.6, 0.75 | 0.55 | 2 | Guard Chasseurs a Cheval (2 sqn) x1 | derivable | per-regiment class: Guard Chasseurs/Mamelukes, Cossacks, Guard Hussars [D] |
| austerlitz | fr | light_cav | quality | 0.8, 0.9 | 0.68 | 8 | 8e Chasseurs a Cheval x1 | derivable | per-regiment class: Guard Chasseurs/Mamelukes, Cossacks, Guard Hussars [D] |
| cannae | car | gallic_warrior | discipline | 0.65 | 0.45 | 36 | Gauls W front 1 x1 | COMPENSATION | 36 Gallic companies stiffened to q 0.72 / d 0.65 / exp 0.7 / mot 0.3, above the Iberians beside them; conduct/cannae.md 2.3, 6.3 says the Gauls were the least reliable part (exp 0.5, mot -0.1..0.2). Holds the thin crescent long enough for the envelopment. Replaced under `sourced_k` |
| cannae | car | gallic_warrior | quality | 0.72 | 0.6 | 36 | Gauls W front 1 x1 | COMPENSATION | 36 Gallic companies stiffened to q 0.72 / d 0.65 / exp 0.7 / mot 0.3, above the Iberians beside them; conduct/cannae.md 2.3, 6.3 says the Gauls were the least reliable part (exp 0.5, mot -0.1..0.2). Holds the thin crescent long enough for the envelopment. Replaced under `sourced_k` |
| cannae | rom | roman_cav | discipline | 0.5 | 0.55 | 1 | Allied horse x7 | derivable | allied horse slightly below Roman equites [D] |
| cannae | rom | roman_cav | quality | 0.47 | 0.5 | 1 | Allied horse x7 | derivable | allied horse slightly below Roman equites [D] |
| cowpens | br | awi_redcoat | quality | 0.55, 0.68, 0.8 | 0.78 | 3 | 7th Foot (Royal Fusiliers) x2 | sourced | 7th Foot largely recruits, Legion infantry provincial, light infantry picked (conduct/cowpens.md 2) [S] |
| cowpens | br | light_dragoon_awi | discipline | 0.45 | 0.6 | 1 | Legion dragoon troop x3 | sourced | Legion cavalry refused a charge (conduct/cowpens.md 5) [S]; McCall mounted militia |
| cowpens | br | light_dragoon_awi | quality | 0.6, 0.62 | 0.72 | 2 | Legion dragoons (left) x1 | sourced | Legion cavalry refused a charge (conduct/cowpens.md 5) [S]; McCall mounted militia |
| cowpens | us | light_dragoon_awi | discipline | 0.45 | 0.6 | 1 | Mounted militia (McCall) x1 | sourced | Legion cavalry refused a charge (conduct/cowpens.md 5) [S]; McCall mounted militia |
| cowpens | us | light_dragoon_awi | quality | 0.5 | 0.72 | 1 | Mounted militia (McCall) x1 | sourced | Legion cavalry refused a charge (conduct/cowpens.md 5) [S]; McCall mounted militia |
| cowpens | us | militia | discipline | 0.55 | 0.28 | 2 | Virginia militia (ex-Continentals, left) | sourced | Virginia militia of ex-Continentals (conduct/cowpens.md 2) [S] |
| cowpens | us | militia | quality | 0.55 | 0.32 | 2 | Virginia militia (ex-Continentals, left) | sourced | Virginia militia of ex-Continentals (conduct/cowpens.md 2) [S] |
| cynoscephalae | rom | roman_legionary | discipline | 0.8 | 0.7 | 8 | Legio II hastati x10 | derivable | veteran legions of the Hannibalic war (Livy 32.9) raise hastati to q 0.7; but Caesar's Gallic veterans at Pharsalus keep the library 0.55, so the rule is not applied consistently |
| cynoscephalae | rom | roman_legionary | quality | 0.7 | 0.55 | 8 | Legio II hastati x10 | derivable | veteran legions of the Hannibalic war (Livy 32.9) raise hastati to q 0.7; but Caesar's Gallic veterans at Pharsalus keep the library 0.55, so the rule is not applied consistently |
| cynoscephalae | rom | roman_triarius | discipline | 0.85 | 0.85 | 4 | Legio II triarii x10 | derivable | as above |
| cynoscephalae | rom | roman_triarius | quality | 0.8 | 0.75 | 4 | Legio II triarii x10 | derivable | as above |
| gaugamela | mac | greek_cav | discipline | 0.5, 0.55, 0.6, 0.7, 0.75, 0.8 | 0.75 | 7 | Thessalian ile x6 | derivable | per-contingent class from Arrian 3.11-13 (Thessalians, Royal Kinsmen, levies, mercenaries) [D] |
| gaugamela | mac | greek_cav | quality | 0.6, 0.62, 0.68, 0.72, 0.8, 0.84 | 0.82 | 7 | Thessalian ile x6 | derivable | per-contingent class from Arrian 3.11-13 (Thessalians, Royal Kinsmen, levies, mercenaries) [D] |
| gaugamela | mac | greek_light | discipline | 0.3 | 0.45 | 1 | Baggage guard and servants x2 | derivable | per-contingent class from Arrian 3.11-13 (Thessalians, Royal Kinsmen, levies, mercenaries) [D] |
| gaugamela | mac | greek_light | quality | 0.3, 0.6 | 0.5 | 3 | Balacrus' javelin-men x2 | derivable | per-contingent class from Arrian 3.11-13 (Thessalians, Royal Kinsmen, levies, mercenaries) [D] |
| gaugamela | mac | merc_hoplite | quality | 0.72, 0.82 | 0.78 | 2 | Veteran mercenary hoplites x2 | derivable | per-contingent class from Arrian 3.11-13 (Thessalians, Royal Kinsmen, levies, mercenaries) [D] |
| gaugamela | per | horse_archer | quality | 0.74 | 0.7 | 1 | Scythian/Massagetae horse archers x3 | derivable | per-contingent class from Arrian 3.11-13 (Thessalians, Royal Kinsmen, levies, mercenaries) [D] |
| gaugamela | per | merc_hoplite | quality | 0.8 | 0.78 | 1 | Greek mercenary hoplites x3 | derivable | per-contingent class from Arrian 3.11-13 (Thessalians, Royal Kinsmen, levies, mercenaries) [D] |
| gaugamela | per | persian_heavy_cav | discipline | 0.5, 0.7 | 0.55 | 2 | Syrian/Mesopotamian horse x3 | derivable | per-contingent class from Arrian 3.11-13 (Thessalians, Royal Kinsmen, levies, mercenaries) [D] |
| gaugamela | per | persian_heavy_cav | quality | 0.52, 0.58, 0.6, 0.66, 0.72, 0.8 | 0.68 | 7 | Armenian/Cappadocian horse x5 | derivable | per-contingent class from Arrian 3.11-13 (Thessalians, Royal Kinsmen, levies, mercenaries) [D] |
| gaugamela | per | persian_levy | quality | 0.28 | 0.3 | 1 | Levy infantry (reserve) x4 | derivable | per-contingent class from Arrian 3.11-13 (Thessalians, Royal Kinsmen, levies, mercenaries) [D] |
| hastings | nm | norman_archer | ammo | 3.0 |  | 3 | Breton archers x2 | COMPENSATION | 3 loads of 40 arrows a man, no source; stands in for the missing resupply from the carts (combat_realism_report.md 1, 3). Replaced by the `resupply` switch with a sourced quiver of 24 |
| hastings | nm | norman_archer | discipline | 0.5 | 0.6 | 1 | Breton archers x2 | derivable | Bretons on the Norman left below the Normans: they broke first (WP II.17) [S] |
| hastings | nm | norman_infantry | discipline | 0.4 | 0.55 | 1 | Breton infantry x4 | derivable | Bretons on the Norman left below the Normans: they broke first (WP II.17) [S] |
| hastings | nm | norman_infantry | quality | 0.55 | 0.62 | 1 | Breton infantry x4 | derivable | Bretons on the Norman left below the Normans: they broke first (WP II.17) [S] |
| hastings | nm | norman_knight | discipline | 0.45 | 0.6 | 1 | Breton knights x6 | derivable | Bretons on the Norman left below the Normans: they broke first (WP II.17) [S] |
| hastings | nm | norman_knight | quality | 0.7 | 0.8 | 1 | Breton knights x6 | derivable | Bretons on the Norman left below the Normans: they broke first (WP II.17) [S] |
| hydaspes | ind | indian_elephant | quality | 0.55 | 0.55 | 1 | Elephants (17) x5 | derivable | per-contingent class (Dahae, Bactrian, Arachosian horse; elephants) [D] |
| hydaspes | mac | companion_cav | quality | 0.88 | 0.95 | 1 | Hipparchy (Coenus/Demetrius) x2 | derivable | per-contingent class (Dahae, Bactrian, Arachosian horse; elephants) [D] |
| hydaspes | mac | greek_cav | quality | 0.65 | 0.82 | 1 | Arachosian/Paropamisadae horse x2 | derivable | per-contingent class (Dahae, Bactrian, Arachosian horse; elephants) [D] |
| hydaspes | mac | horse_archer | discipline | 0.6 | 0.5 | 1 | Dahae horse archers x5 | derivable | per-contingent class (Dahae, Bactrian, Arachosian horse; elephants) [D] |
| hydaspes | mac | horse_archer | quality | 0.75 | 0.7 | 1 | Dahae horse archers x5 | derivable | per-contingent class (Dahae, Bactrian, Arachosian horse; elephants) [D] |
| hydaspes | mac | persian_heavy_cav | discipline | 0.65 | 0.55 | 1 | Bactrian/Sogdian horse x4 | derivable | per-contingent class (Dahae, Bactrian, Arachosian horse; elephants) [D] |
| hydaspes | mac | persian_heavy_cav | quality | 0.72 | 0.68 | 1 | Bactrian/Sogdian horse x4 | derivable | per-contingent class (Dahae, Bactrian, Arachosian horse; elephants) [D] |
| leuctra | spartan | greek_cav | discipline | 0.4 | 0.75 | 1 | Lacedaemonian horse x2 | sourced | Lacedaemonian horse "exceedingly poor" (Xen. Hell. 6.4.10-11) [S] |
| leuctra | spartan | greek_cav | quality | 0.4 | 0.82 | 1 | Lacedaemonian horse x2 | sourced | Lacedaemonian horse "exceedingly poor" (Xen. Hell. 6.4.10-11) [S] |
| marathon | persian | persian_sparabara | discipline | 0.65 | 0.5 | 1 | Persian & Sakae hazarabam (centre) x8 | sourced | the centre was the Persians proper and the Sakae, the best of the army (Hdt 6.113) [S]; value between sparabara and immortal [D] |
| marathon | persian | persian_sparabara | quality | 0.62 | 0.45 | 1 | Persian & Sakae hazarabam (centre) x8 | sourced | the centre was the Persians proper and the Sakae, the best of the army (Hdt 6.113) [S]; value between sparabara and immortal [D] |
| pydna | mac | greek_cav | quality | 0.8 | 0.82 | 1 | Macedonian cavalry (left, toward the riv | derivable | per-contingent class [D] |
| pydna | mac | greek_light | quality | 0.6 | 0.5 | 1 | Thracians (river) x4 | derivable | per-contingent class [D] |
| pydna | mac | phalangite | discipline | 0.86, 0.88, 0.9, 0.96 | 0.88 | 4 | Leukaspides (white shields) x28 | derivable | Agema, chalkaspides, leukaspides by corps reputation (Livy 44.41; Plut. Aem. 18) [D] |
| pydna | mac | phalangite | quality | 0.84, 0.86, 0.9, 0.96 | 0.88 | 4 | Leukaspides (white shields) x28 | derivable | Agema, chalkaspides, leukaspides by corps reputation (Livy 44.41; Plut. Aem. 18) [D] |
| pydna | rom | roman_legionary | discipline | 0.6, 0.8 | 0.7 | 10 | Ala sinistra hastati x10 | derivable | as Cynoscephalae; Paelignians lower [D] |
| pydna | rom | roman_legionary | quality | 0.65, 0.7 | 0.55 | 10 | Ala sinistra hastati x10 | derivable | as Cynoscephalae; Paelignians lower [D] |
| pydna | rom | roman_triarius | discipline | 0.85 | 0.85 | 4 | Ala sinistra triarii x10 | derivable | as Cynoscephalae |
| pydna | rom | roman_triarius | quality | 0.8 | 0.75 | 4 | Ala sinistra triarii x10 | derivable | as Cynoscephalae |
| thermopylae | greek | greek_hoplite | quality | 0.55, 0.6, 0.62 | 0.65 | 4 | Thespian hoplites (north) x1 | sourced | Phocians, Thebans (held as hostages, Hdt 7.222), Thespians [S] |
| thermopylae | persian | immortal | fatigue | 0.35 |  | 1 | Immortals (flank column) x10 | derivable | night march over the Anopaea path (Hdt 7.217); a physio formula over march distance could produce it |
| thermopylae | persian | persian_sparabara | quality | 0.4, 0.55 | 0.45 | 2 | Persian hazarabam x4 | derivable | Persian vs allied waves (Hdt 7.210-211) [D] |
| waterloo | al | allied_line | discipline | 0.5, 0.55, 0.58, 0.6 | 0.55 | 21 | 7th Line (Belgian) x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | allied_line | quality | 0.45, 0.5, 0.52, 0.55, 0.58 | 0.52 | 27 | 1/2nd Nassau (Hougoumont) 1 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | br_guards | quality | 0.9 | 0.88 | 4 | Coldstream light companies 1 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | br_heavy_cav | quality | 0.74 | 0.72 | 7 | 1st Life Guards x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | br_line | quality | 0.78, 0.8, 0.82 | 0.75 | 9 | 1st Line Bn KGL x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | br_rifles | ammo | 0.2 |  | 5 | 2nd Light KGL coy 1 x1 | sourced | KGL 2nd Light at La Haye Sainte ran out of Baker ammunition (Baring's account) [S] |
| waterloo | al | br_rifles | quality | 0.6, 0.7, 0.8, 0.85 | 0.85 | 9 | Hanoverian Field Jagers (Hougoumont) x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | cuirassier | quality | 0.65 | 0.82 | 1 | Dutch Carabiniers (Trip) x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | foot_art_6 | quality | 0.75 | 0.7 | 8 | Sympher (KGL horse) battery x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | foot_art_9 | quality | 0.75 | 0.72 | 8 | Bolton battery x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | horse_art | quality | 0.75 | 0.8 | 3 | Mercer's G Troop RHA battery x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | landwehr | discipline | 0.5 | 0.45 | 24 | 1st Silesian Landwehr 1/3 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | landwehr | quality | 0.42, 0.5 | 0.42 | 36 | Landwehr Bremervorde x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | light_cav | discipline | 0.4 | 0.55 | 1 | Cumberland Hussars x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | light_cav | quality | 0.45, 0.5, 0.55, 0.6, 0.68 | 0.68 | 17 | 11th Light Dragoons x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | al | prussian_line | quality | 0.62 | 0.62 | 24 | 18th IR 1/3 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | cuirassier | discipline | 0.75 | 0.62 | 2 | Grenadiers a Cheval 1 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | cuirassier | quality | 0.88, 0.9 | 0.82 | 4 | 1er Carabiniers x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | dragoon | discipline | 0.75 | 0.6 | 2 | Empress Dragoons 1 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | dragoon | quality | 0.9 | 0.68 | 2 | Empress Dragoons 1 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | foot_art_6 | quality | 0.85 | 0.7 | 1 | Young Guard foot battery x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | foot_art_9 | quality | 0.85 | 0.72 | 2 | Old Guard foot battery x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | fr_old_guard | discipline | 0.88 | 0.92 | 8 | 3e Grenadiers 1/2 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | fr_old_guard | quality | 0.88 | 0.93 | 8 | 3e Grenadiers 1/2 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | horse_art | quality | 0.85 | 0.8 | 3 | Guard horse battery 1 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | lancer | discipline | 0.7 | 0.65 | 2 | Guard Lancers (Red) 1 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | lancer | quality | 0.85 | 0.78 | 2 | Guard Lancers (Red) 1 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | light_cav | discipline | 0.7 | 0.55 | 2 | Guard Chasseurs a Cheval 1 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| waterloo | fr | light_cav | quality | 0.85 | 0.68 | 2 | Guard Chasseurs a Cheval 1 x1 | derivable | per-battalion class (Dutch-Belgian militia, Landwehr, KGL, Guard) from Siborne/Adkin [D] |
| zama | car | gallic_warrior | discipline | 0.5 | 0.45 | 2 | Ligurians & Celts W x12 | derivable | Ligurian and Celtic mercenaries [D] |
| zama | car | gallic_warrior | quality | 0.6 | 0.6 | 2 | Ligurians & Celts W x12 | derivable | Ligurian and Celtic mercenaries [D] |
| zama | car | iberian_scutarius | quality | 0.8 | 0.7 | 1 | Veterans of Italy E x15 | sourced | the veterans of Italy (Polyb. 15.11.2) [S] |
| zama | car | libyan_heavy | discipline | 0.7 | 0.9 | 2 | Libyans & Carthaginians W x15 | sourced | the second line was Libyans and Carthaginian citizens of mixed quality (Polyb. 15.11, 15.13) [S] |
| zama | car | libyan_heavy | quality | 0.72 | 0.88 | 2 | Libyans & Carthaginians W x15 | sourced | the second line was Libyans and Carthaginian citizens of mixed quality (Polyb. 15.11, 15.13) [S] |

## 3. Experience, motivation and rest

979 settings (command defaults inherited by their groups, and group values). They feed the starting-morale
formula (world.rs) and a few melee and fire terms. They are the scenario's [D] design values, and every battle's
research note lists them with its qualitative grounds (for example conduct/zama.md 6.2: hastati experience 0.8,
mercenaries 0.3 / -0.2, veterans of Italy 0.9 / 0.4 / 0.7; conduct/marathon.md 6.3: Athenians 0.6 / 0.7 / 0.8).
Spot checks against the notes (Zama, Marathon, Pharsalus, Cannae) match within 0.05, with one exception:

| battle | groups | scenario | research note | verdict |
|---|---|---|---|---|
| Cannae | 36 Gallic companies | experience 0.7, motivation 0.3 | experience 0.5, motivation -0.1 to 0.2 ("the Gauls are less reliable, partly from defections", conduct/cannae.md 2.3, 6.3) | **compensation** (with the quality and discipline rows in 2) |
| Austerlitz | Friant, Gudin, Bourcier, Davout's guns | rest 0.2-0.3, fatigue 0.4-0.55 | the forced march from Vienna (conduct/austerlitz.md) | derivable: the physiology model could produce both from the march distance and time; today they are constants |
| Thermopylae | Hydarnes' Immortals | fatigue 0.35 | the night march over the Anopaea path (Hdt 7.217-218) | derivable, as above |

## 4. Leader personality

392 leaders carry up to seven traits (skill, aggression, initiative, caution, charisma, obedience, courage):
2,544 numbers in all. They are [D] readings of the sources' character sketches (Darius' low courage,
Arrian 3.14; Ney's aggression), not outcome fits. One pattern is filler: 93 leaders in Austerlitz (44) and
Waterloo (49) carry `aggression 0.58`, the value the scenario generator wrote for every brigadier without a
sketch (commit 835a7b6). **Unsourced**, but uniform across both armies, so it does not favour a side.

## 5. Script timings and condition thresholds

Every scenario scripts its orders by clock time (`at`, 314 entries) and by condition (`when`, 172 entries).
The clock times are the sources' times (or [D] where the sources give none) and are the orders, not outcomes,
in line with modelling principle 1. The thresholds inside the conditions are hand-set numbers, and the bug hunt
(/tmp/claude-0/bughunt/morale.md 3, 4) found two faults that make many of them compensations:

- **`routed` counted casualties as flight.** The condition was `1 - fighting/present` (killed, wounded,
  captured and stragglers counted as "routed"), while scenario.rs documents it, and the notes read it, as the
  men running. Every `routed` fraction (80 uses in 14 battles) was set against that count: Washington's charge
  at Cowpens fired with 0% of the British line in flight, and Caesar's second lines went in at 9-10% in flight
  for a 20% trigger. `routed_k 1` (from the bug hunt patch) counts the men in flight.
- **Dead triggers.** Some conditions never become true in the engine, so the sourced manoeuvre never happens or
  is left to initiative.

The re-derivation rule, used for every `routed` trigger (the sources give words, not fractions): where the
source says the body **broke, fled or was beaten**, the trigger is half its men in flight (0.5); where it says the
body **gave ground or fell into disorder**, the trigger is its first bodies in flight, a fifth of its men (0.2).
Triggers whose fraction already matched the rule are left as they are. The re-derived conditions are in each
entry's `sourced_when` with the citation in `sourced_note`, and are read only with `sourced_k` (written for
`routed_k` on).

| battle | entries | old condition | re-derived (`sourced_when`) | source and verdict |
|---|---|---|---|---|
| Cannae | 11, 12 (Libyans wheel in) | Roman `zone_held pocket` or centre fatigue > 0.5: **dead** (the Gallic centre keeps 11-15k men in the pocket; its fatigue peaks at 0.2) | the pocket, or Roman bodies within 250 m of the Libyan block | Polybius 3.115.8-9: the Romans came so far that they had the Libyans on both flanks. Compensation (dead trigger) |
| Pharsalus | 4, 9, 14 (second lines attack) | first line fatigue > 0.5 (**dead**: max 0.46) or `routed 0.2` (fired on casualties) | the first line engaged | BC 3.89: only the third line was held back; the first two are the fighting acies. Compensation |
| Pharsalus | 15-17 (third line) | engaged and (Pompeian horse routed 0.5 or fatigue > 0.6, **dead**) | engaged and Pompeian horse routed 0.5 | BC 3.94.1 "eodem tempore". Compensation (dead branch) |
| Pharsalus | 19, 22, 24 | Caesar's horse `routed 0.3/0.4` | 0.2 (gave ground) | BC 3.93. Rule |
| Agincourt | 9 | wings `routed 0.3` | 0.2 (driven back) | Monstrelet. Rule |
| Agincourt | 14-17 (archers fall on) | engaged and `ammo_below 0.05`: **dead** (the wedges keep 40-50% of their arrows) | unchanged | sourced ("when their arrows ran out", Gesta; Curry p.159). The fault is the archers' arrow use, not the trigger: reported to the fire owner |
| Cowpens | 9, 10 | British line `routed 0.3/0.4` | 0.2 (gave way) | Babits; Tarleton. Rule |
| Cowpens | 3 | militia `routed 0.25` | unchanged | the militia retired by plan, not in flight: under `routed_k` this trigger means flight and may not fire. Needs a "withdrawing" condition (not built) |
| Cowpens | 6, 7 | `enemy_near 90 / 70` from the command **centroid** | unchanged | the definition is wrong (centroid of a line to an enemy body centre): 7 never fires. Reported to the command.rs owner |
| Austerlitz | 36 | `enemy_near 600` from the centroid | unchanged | as Cowpens: never fires. Reported |
| Cynoscephalae | 10 | Macedonian left `routed 0.3` | 0.5 (in rout) | Livy 33.9.7-8. Rule |
| Gaugamela | 28 | Persian right `routed 0.6` | 0.5 | Arrian 3.15.3. Rule |
| Hastings | 11, 12 | Bretons `routed 0.25` | 0.5 (fled) | WP II.17. Rule |
| Hydaspes | 12-14, 16-18, 21 | `routed 0.6 / 0.4` | 0.5 (routed) / 0.2 (disorder) | Arrian 5.15-18. The 0.6 values were sequencing devices; the clock already orders them. Rule |
| Leuctra | 15 | Spartan army `routed 0.3` | 0.2 (gave way) | Xen. 6.4.14. Rule |
| Marathon | 9-11 | wings `routed 0.4` | 0.5 | Hdt 6.113. Rule |
| Pydna | 9 | phalanx `routed 0.4` | 0.5 | Plut. Aem. 21. Rule |
| Waterloo | 21-26, 40, 49-53 | `routed 0.2-0.4` | 0.5 (broken) / 0.2 (Guard falling back) | Siborne and the traditional accounts. Rule |
| Zama | 8-12, 17 | `routed 0.4 / 0.45` | 0.5 | Polybius 15.12-13. Rule |

48 entries carry a `sourced_when`. The remaining `routed` triggers already sit at 0.5 for a body the source
calls broken and are read the same under `routed_k`. `enemy_near` distances (53 uses) are the trigger distances
of charges and fire and are derivable, apart from the centroid fault. Cannae's `fatigue_above 0.5` and
Pharsalus' 0.5/0.6 were the only fatigue triggers; both are dead.

Scripted outcomes (`surrender`, `leave_field`, `withdraw`) were all checked: each is a sourced decision with a
condition that waits for its cause (Thebans going over at Thermopylae, Hdt 7.233; Pompey riding off, Caesar
BC 3.94; the Agincourt rearguard leaving, Monstrelet; Cowpens' misunderstood order, conduct/cowpens.md). None
fires on a clock time alone.

## What is replaced, and how

| knob | replacement | switch |
|---|---|---|
| `army_break` (30 sides) | the committed-line army rule (morale_cohesion.md 8; Clausewitz IV.4) with commands' second echelons not counted as reserve | `army_rule 1` + `reserve_cmd_k 1` |
| `army_break` (diagnostic) | the schema default for every side: measures what the per-battle values are worth | `army_break_k 1` |
| Cannae Gallic quality, discipline, experience, motivation | the research note's values in a `sourced` block on each group | `sourced_k 1` |
| Hastings archer `ammo 3.0` | the quiver of 24 and the carts | `resupply 1` (existing) |
| 48 script triggers (`routed` fractions, dead fatigue and zone triggers) | `sourced_when`, re-derived by one rule from the sources' words | `sourced_k 1` with `routed_k 1` |
| `routed` condition (casualties counted as flight) | men in flight (bug hunt morale.md 3) | `routed_k 1` |
| army-break count (off-map pursuers, embarked men, gone bodies' absent men) | counted (bug hunt morale.md 9) | `army_count_k 1` |
| Thermopylae `no_retreat` ignored under the old rule | honoured (bug hunt morale.md 5) | `noret_all 1` |

Results: docs/research/audit/compensation_report.md.
