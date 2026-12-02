# Modeling principles

1. **Outcomes are emergent.** Orders are scripted (what a commander told his troops); what happens is not.
2. **Formulas, not constants.** Almost nothing in a battle is a constant. Rates -- melee and pursuit lethality,
   morale drain and recovery, fatigue, leader risk, charge success, rally -- are functions of the physical inputs
   that drive them: weapon vs armour, formation, depth and frontage, fatigue, cohesion, terrain and slope,
   era and drill, morale state, time actually in contact, distance, numbers. A bare number is acceptable only as
   (a) a unit conversion set once from a clean, sourced anchor, or (b) a sourced physical quantity (a walking
   speed, a bow's range, a horse's gallop).
3. **One mechanism per cause, counted once.** No term may model an effect another term already models, no
   per-pair effect may be summed over neighbours without sharing, and no constant may exist to cancel another
   term. Audits: docs/research/audit/.
4. **Every number cited.** Sources in the code comment or in docs/research/params/.
5. **Never fit to whole-battle totals.** Calibrate per matchup against sourced anchors; battle fidelity is the
   check, not the objective. A score drop from making a mechanism correct is traced to the missing mechanism,
   not hidden with a new compensation.
6. **Switches.** Engine changes land behind Tuning switches defaulting to the old behaviour (README, "Tuning
   switches"). Each is A/B tested over the whole suite on the pod: `scripts/runpod/podab.sh` starts at 4 seeds and
   extends to 8, 16 and 24 only while the summed real-battle delta is inside 2.5 sigma of paired seed noise
   (thresholds 40/28/20/16 points). A sourced, correct mechanism is then adopted by flipping the default unless the
   A/B says worse, the realism audit gets worse (`drift_idle`, scripts/analysis/realism_audit.py), or the
   physical-invariant counts rise (`battlesim inv`: zero tolerance for friendly overlap and teleports). Realism wins
   over score: a drop is reported as a masked mechanism, not tuned away. `BSIM_TUNE` and scenario `tuning` blocks
   reject unknown keys.
7. **Inputs before mechanisms.** When a battle diverges from history, first check the inputs against the
   sources, with page or section numbers: the troops' state the night before (rest, food, wet), the ground, each
   force's arrival route and time, deployment geometry (frontage, depth) and strongpoints. Geometry and timing
   cascade, so they come first. Only then add an engine mechanism, as a general formula (no battle names in engine
   code). The phase-by-phase comparisons are in docs/research/audit/circ_<battle>_report.md, and the open items in
   docs/research/BATTLE_TODO.md.
8. **Held-out battles** (heldout/) are validated by a separate agent and never read or tuned on by the main
   development loop; only their scores are reported.
