# Scoring report: breakdown (build C)

No score change: the same runs give the same numbers (suite 73.3 at 4 seeds on the pod, with contact and physical).

`battlesim eval` now prints, per battle:
- every checkpoint (as before), then each aspect's closeness, its battle weight, its number of checks and the
  points of fidelity it costs;
- a `!!! PHYSICAL INVARIANTS VIOLATED` line when any hard invariant is broken, with the mean count per run;
- the worst checkpoints ranked by points lost (aspect share x check share x (1 - closeness)), with what the
  median run did (`measured`), what was expected (the source `desc`), and z per component;
- a per-command table: points lost by checks naming it, mean disposition z for pos / facing / front / depth,
  mean contact z, hard physical violations per run by its bodies, and its facing-away and melee-gap shares.

Given several scenarios it ends with a suite summary: mean closeness per aspect, and the 10 (`--top K`) worst
checkpoints overall. `--json` prints the same as one JSON document; `BSIM_EVAL_JSON=1` appends one
`EVAL_JSON {...}` line per battle to the text output (so the pod's per-scenario outputs carry it).

`scripts/analysis/fidelity_report.py` turns any number of these (files, directories, several seed ranges
merged by runs) into a markdown report: suite aspect table and bars, per-battle aspect bars, top issues,
command table, and `--vs` for an A/B by battle and aspect, with the old score (without contact and physical)
alongside. The first report, at the defaults and against the JB bundle, is
`docs/research/audit/fidelity_breakdown.md`.

README Fidelity section rewritten: the aspects and their weights, how contact and physical are scored, and the
breakdown usage.

JB final bundle against the defaults (pod, seeds 1-4, same binary), summed over the 15 battles:
old score -9.7, with contact -2.1, with contact and physical -7.4.
