# Roundshot grazing fire on the real ground (`graze_k`)

Trigger: Waterloo on real elevation (ac37f89) dropped 79.6 -> 77.0. d'Erlon's waiting columns stand on the
real forward slope ~1,250 m from the Allied guns, and the 54e/55e column loses ~1,000 men to roundshot before
13:00 (seed 1), its skirmish screen breaks and Quiot halts short of La Haye Sainte.

## 1. Trace: how roundshot was computed (combat.rs `FireMode::Roundshot`)

| Step | Old code | Note |
|---|---|---|
| Hit probability | `w.p_at(r)` from the weapon table (6-pdr 0.18 at 1,100 m, 0.06 at 1,300 m; 9-pdr 0.20 at 1,200 m) x art_mult x smoke/fog x quality x elevation bonus (1 + dz/r, 0.85-1.15) | firm-ground practice figures (Mueller 1811: 17 % at 1,097 m incl. bounds) |
| Dispersion with range | only inside the p_hit table | none of its own |
| Ricochet | one flat factor `1 - wet x mud_sens x 0.6`, floor 0.3, on every shot at every range | 0.6 unsourced; no angle, no slope |
| Files struck | path through the body (depth / cos, or width / sin) x density x lane (0.7 m), clamp 0.3..20, then ^0.85 x lethality | the whole path is lethal |
| Column depth | through `path` (12-rank column: 12-17 m, 13-19 men) | |
| Terrain profile | only the elevation bonus and line of sight; `rev_slope_k` (off) thins files behind a crest | a ball landing short on a rising or soft slope bounced on exactly as on flat firm ground |

Measured (seed 1, BSIM_DEBUG_FIRE): 3,024 balls at 1,000-1,600 m on the 54e/55e column, 925 casualties,
0.31 per ball (Sandham's 9-pdrs 0.47). The column is hit by ten batteries from 11:34 to 13:00, i.e. ~3,000 balls in 86 minutes from ~74 guns
(0.47 rounds per gun per minute on this one target).

## 2. Sourced numbers

| Figure | Value | Source | Mark |
|---|---|---|---|
| First-graze scatter in range, 6-pdr | SD 101 paces at 1,300, 107 at 1,500 (40 shots each, very hard level ground) -> sigma = 0.075 r | von Decker, Militair-Wochenblatt 8 (1823), tr. van Uythoven, Smoothbore Ordnance Journal 7, Table 2 (pp. 45-46) | [V] |
| Hits at infantry height | 8 of 40 at 1,300 and at 1,500 paces (20 %); 7 + 4 of them had grazed first; of 15 + 25 balls grazing short of the wall 7 + 4 struck at infantry height | same, Table 12 (p. 53) | [V] |
| Covered space (lethal length about a graze) | infantry 50 paces, cavalry 80 paces on average | same, p. 53 | [V] |
| Leitfaden hit rates | 3 deg elevation 1/7-1/6 hits; 800-1,200 paces 1/3-1/2; 1,500 paces hardly 1 in 10 | Prussian Leitfaden pp. 294-296, via von Decker p. 52 | [V] (quoted) |
| Men out of action, 40 direct shots | 16 infantry at 1,300 and at 1,500 paces, counting the first graze only (0.4 per ball against a line, hard ground) | von Decker p. 52 | [V] |
| Elevation vs first graze, 6-pdr | 3 1/4 deg -> mean 1,318 Prussian paces (992 m); Pocket Gunner 3 deg -> 1,250 paces | von Decker pp. 45-46 | [V] |
| British point-blank rule | 200 yd at 0 deg; +100 yd per 1/4 deg to 600 yd; +50 yd per 1/4 deg to 1,000 yd | Artillerist's Manual and British Soldier's Compendium (Gutenberg 73341), via search summary | [S] |
| Mueller 1811 hit rates, 6-pdr, company target | 100 % 475 m, 31 % 869 m, 17 % 1,097 m (incl. bounds) | allthingsliberty.com (artillery.md S3) | [S] |
| Critical ricochet angle of a sphere | theta_c = 18 deg / sqrt(specific gravity relative to the medium); steel cannonball on water ~7 deg | Johnson & Reid 1975 via Physics Today "Water skipping stones and spheres"; arXiv 2002.01468 | [S] |
| Saturated soil bulk density | 1.8-2.1 g/cm3 (1.95 used) | soil-mechanics texts | [S] |
| Sphere drag by Mach number | ~0.47 subsonic, ~0.85 at M 1, ~0.95 at M 1.2-1.5 | Miller & Bailey, J. Fluid Mech. 93 (1979) | [S] |
| Waterloo: balls ploughed in | soaked ground cut the bounds; three or four bounds before rest | Roberts 2005; erenow battlefield guide ch. 6 (artillery.md S6, S7) | [S] |
| Primary Waterloo account of balls burying (Mercer, Siborne letters) | -- | searched, not found (Gutenberg unreachable this session) | not found |
| Hughes, Firepower: hit rates at 600-1,200 m by calibre | -- | searched, not found | not found |
| Scharnhorst's own trials, RA trials 1810-15 | -- | searched, not found (only the Leitfaden via von Decker) | not found |
| Effect of the ground profile on grazing fire | hard vs soft ground decides the bound more than range ("not the distance... but the state of the ground", von Decker p. 52); Scharnhorst: a gun on a height loses its grazing effect (Hughes, Firepower p. 30, via rev_slope_k) | [V] / [S] |

## 3. Mechanism (crates/sim/src/graze.rs, Tuning `graze_k`)

1. **Descent angle by range** from the ball's flight with drag (weapon `shot_kg` = nominal calibre x 0.4536 kg;
   iron 7,200 kg/m3; muzzle 1.1 m; Miller-Bailey sphere drag). Check: 6-pdr at 439 m/s gives 531 yd at 1 deg and
   1,008 yd at 3 deg (rule: 600 / 1,000) and 960 m at 3 1/4 deg (von Decker: 992 m). At 1,250 m the ball comes
   down at ~8-10 deg (the vacuum arc used before for masking says 1.8 deg).
2. **First grazes** scatter N(r, 0.075 r) about the front of the target (the gun is laid to graze there).
3. **Direct balls** graze within the body or the covered space h / tan(incidence) beyond its front; incidence =
   descent + slope of the ground along the line of fire at the target. **Short balls** reach the body by their bound:
   11/40 of them on firm ground (von Decker), entering with the old path.
4. **Soft ground**: share = wetness x mud_sens (as before). On it a ball whose incidence exceeds theta_c = 9.4 deg
   buries: a short ball is lost; a ball grazing inside the body strikes only the files within the covered space
   before it (mean depth x cover / (depth + cover)). The incidence of each ball follows its own range (the scatter)
   and the slope of the ground it lands on (at the target, and over sigma metres short of it).
5. Firm ground gives exactly the table (factors 1); near guns (flat descent) ricochet even on wet ground, so the
   flat 0.6 penalty no longer falls on close fire.

## 4. Result

Measured, seed 1 Waterloo, 54e/55e at ~1,250 m: incidence 8-10 deg + 0.6-4.8 % slope, soft share 0.63; p_mult
0.63-0.89, files_mult 0.78-1.00 against the old flat 0.62. Long-range balls on the column 3,103, casualties 974,
0.31 per ball (old 0.31). **The physics gives about what the flat factor gave at this range on this ground**: the
massacre is not per-ball lethality.

The per-ball figure is in line with the trials: von Decker's 6-pdr put 0.4 infantrymen out of action per ball at
1,130 m against a line on very hard ground counting the first graze only; the sim's 0.31 per ball at 1,250 m on wet
ground against a 12-rank column is, if anything, low. What is out of line is the **volume**: ~3,000 balls on one
brigade column in 86 minutes (~74 guns, 0.47 rounds per gun-minute on this one target, rof 1.5/min from the moment
the target is inside max range). The whole battle's expenditure was ~42,000 rounds by both sides over the day
(~540 guns: ~0.16 rounds per gun-minute on average; historyrise.com summary [S], unverified).

## Gate (graze_k 1 vs 0, local fastrel, same binary)

- A/B 15 battles: chunk 0 (seeds 1-4) on all 15: the 12 battles without roundshot are bit-identical (no weapon
  has shot_kg), so seeds 5-24 were run on the three gunpowder battles. 24 seeds: Austerlitz 77.2 -> 76.8,
  Cowpens 68.2 -> 68.2, Waterloo 77.5 -> 76.4; sum -1.5 (threshold 16): not WORSE.
- inv: 15 x seeds 1-4 with graze_k 1: 60 runs, 0 violations.
- Realism audit, seeds 1-2 (15 battles; only Austerlitz and Waterloo differ): face3 107.3 -> 110.7, holes 41.6 ->
  43.2, idle_off 14.8 -> 16.6 worse; edge 1.63 -> 1.68 worse; relief 1.59 -> 1.43 and melee_far 0.02 -> 0 better.
  Extended to seeds 3-4 on the two battles that differ (8 runs): holes 22.5 -> 23.9, idle_off 5.8 -> 9.0 (two runs:
  Austerlitz s4 0.37 -> 2.06, Waterloo s4 0.31 -> 1.33), face3 71.1 -> 73.5; edge 0.11 -> 0.06 better; overlap,
  rout_thru, drift_idle 0 both.
- **Not adopted** (audit worse; the per-ball change at Waterloo is nil, so the drift is run-to-run divergence, not
  a mechanism the audit can attribute). Landed default 0.

## 5. Open

- Volume of long-range fire (not done here, outside the per-ball mechanism): guns open at full battle rate
  (1.5/min) at any range inside `range`, every battery in reach concentrates on the nearest visible column, and
  nothing husbands ammunition. Candidates, each needing sources: deliberate laying at long range (each shot laid by
  elevation and corrected on the observed first graze, waiting for the smoke to clear), sector fire (batteries
  firing to their front, not all on one target), Wellington's order to engage troops not guns and to save
  ammunition. This is the lever for the Waterloo forward-slope drain.
- Per-cell footing/wetness (land-cover agent): `soft` uses env.wet x the cell's mud_sens; swap in the per-cell
  field when it lands.
- shot_kg is set per library (top-level "shot_kg" map by weapon id) on the built-in roundshot weapons; a scenario-defined roundshot without it keeps the old factor. Debug: BSIM_DEBUG_FIRE=GRAZE (or a target name) prints each shot's descent, slopes, softness and factors.
