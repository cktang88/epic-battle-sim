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
6. **Switches.** Engine changes land behind Tuning switches defaulting to the old behaviour, are A/B tested on
   the pod (4 seeds, extended only when unclear), then adopted by flipping the default. Held-out battles are
   validated by a separate agent and never read by the main session.
