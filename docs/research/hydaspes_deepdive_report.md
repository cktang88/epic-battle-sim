# Hydaspes deep dive (hyd)

Patch: /tmp/claude-0/hyd.diff (based on cdf956c; all switches default off = old behaviour).
Recommended: BSIM_TUNE={"horse_fear_k":1,"elite_demor_cap":0.3,"elite_cap_mode":1,"rampage_away":1,"cav_shun_eleph":100}

## Root causes: why the Macedonian army breaks
1. **The army drain from "La Garde recule".** In the losing seeds the Macedonian rout-drain vector reads army 78-91%.
   Every rout of an `elite` body adds min(0.3, 8 x share) to the side's demoralization, which never decays. The Companions
   are 8 ilai of 225 men, plus 2 hipparchies, and they rout, rally and rout again (cavalry recoils). Each event adds
   about 0.12, so demoralization goes past 1.0 after a few hundred men have recoiled. That gives a constant
   m_army_drain*demor on every body and lowers the break threshold. Seed 4 broke at "56% lost or fleeing" with 32 melee
   casualties.
2. **Horse fear of elephants.** Every cavalry body within 200 m of a fighting enemy elephant group, moving or standing,
   lost a flat 0.15/min of morale (0.078/min after sens). Companion ilai routed after about 10 min standing near
   Porus' stationary elephant line (trace: drain slot 6 = 0.078 while every other drain term was ~0).
3. **Cavalry auto-targets enemies next to the elephants.** Lone ilai charged the Indian infantry and rallied cavalry
   sheltering at the elephant line. Horses refused, the ilai milled about and were taken in the rear. Alexander
   (fighting in front) was killed in about 40% of runs this way.
4. **Rampaging elephants ran off on a random bearing**, half the time into the Macedonians. The sources have them turn
   back on their own side.
Why the Indians survive: when the Macedonians break first, the Indian army is never surrounded. When they don't, it
breaks at 09:00-10:00 as in the sources. Still open: Indian dead/captured stay low (killed ~0.17 vs 0.32-0.68; captured
~0.06 vs 0.2-0.3) because the fugitives escape south unencircled. A lone phalanx taxis advancing into the 28,000-man
Indian mass gets a rear contact and surrenders (hemmed-wavering rule).

## Switches (tuning.rs)
- horse_fear_k=1: only elephants closing on the horses, or in contact with them, drain morale (Arrian 5.11; Heraclea, Zama).
- elite_demor_cap=0.3 + elite_cap_mode=1: for mounted elite bodies, count each body once and cap the side total at 0.3.
  Elite foot keep the old rule, which Zama and Waterloo need. Mode 0 (all bodies) made Hydaspes +13 but Austerlitz -7.8.
- rampage_away=1: maddened elephants run away from the nearest enemy, +-60 deg (Arrian 5.17, Polybius 15.12).
- cav_shun_eleph=100: cavalry does not choose a quarry within 100 m of a fighting enemy elephant group
  (Arrian 5.16.2).
- elite_rally_k (tried, not recommended): withdraw the shock when the body rallies. Hydaspes 66.

## Results (pod, paired base/variant, 24 seeds, podab)
| battle | base | variant | d |
|---|---|---|---|
| hydaspes | 65.3 | 72.0 | +6.7 |
| zama | 83.6 | 86.3 | +2.7 |
| gaugamela | 81.9 | 82.6 | +0.7 |
| cynoscephalae | 79.6 | 80.0 | +0.3 |
| cannae/pydna/waterloo/pharsalus | | | 0.0 |
| austerlitz | 85.7 | 83.1 | -2.7 (noise level) |
Sum +7.8 (podab threshold 10: UNCLEAR). Hydaspes 24-run single variants vs base 62.5: horse_fear 67.7, elite_cap(mode0) 70.9,
both 72.2, +rampage_away 75.4, +shun 76.5. Checkpoints: mac_win 38->62%, phalanx_holds 12->50%, mac_losses 25->50%.
Pydna has no elephants.

Infra note: scripts/runpod/podwait.sh grepped __PENDING__ in the terminal's command echo, so it never saw results
when pod.py returned the echo. Fix: match ^__PENDING__ (/tmp/claude-0/hyd_podwait_fix.diff).
