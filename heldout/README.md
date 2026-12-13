# Held-out validation set

Five battles the engine is **not** tuned against. They test whether mechanisms and shared library
components calibrated on the training battles (`scenarios/*.json`) generalise.

**Keep this folder out of the tuning loop.** Do not read scenario details, bands or checkpoint names
when changing the engine; the validator reports only mechanism-level findings.

## Outcome ceilings

An independent review froze `grading.outcome_checks` for all five scenarios before
running or reviewing scores under the new rule. The selections use the existing
historical ranges and the forces and period covered by each replay. One measure
now excludes wounded men to match its source's count of deaths and prisoners.
Where the sources give only an overall loss estimate, the comparison uses total
casualties. The [same rule as the main suite](../docs/research/audit/outcome_checks.md)
limits each run before averaging. Keep earlier scores separate and preserve these
selections across engine comparisons.

## Coverage

| file | battle | why it is here |
|---|---|---|
| `scenarios/carrhae.json` | Carrhae, 53 BC | missile attrition by horse archers against a static square; feigned flight; cataphracts |
| `scenarios/adrianople.json` | Adrianople, 378 | wagon laager defence; an army attacking before it is deployed; returning cavalry hits a flank |
| `scenarios/bannockburn.json` | Bannockburn (day 2), 1314 | spear blocks advancing on cavalry; confinement by burns; misplaced archers |
| `scenarios/rocroi.json` | Rocroi, 1643 | pike-and-shot era (expected poor library coverage); wing cavalry victory and ride round |
| `scenarios/leuthen.json` | Leuthen, 1757 | oblique order: flank march round the enemy front, refused wing, cavalry counter-stroke |

## Contamination (adversarial review, 2026-12-04)

Four of the five battles are no longer clean held-out tests. Report their scores with this caveat, and read
only Rocroi as a held-out measure (its file, like Bannockburn's, was first committed inside a main-loop commit,
e6af7e8, but no engine change is on record as adopted or designed on its score):

| battle | how it was contaminated |
|---|---|
| Carrhae | 9371813 adopted horse-archer set C quoting "Carrhae 50 -> 85"; bb2180c's ha_standoff was designed from a held-out failure; 6439264 edited `scenarios/carrhae.json` in the main loop |
| Adrianople | 938d577 adopted loose_max_w 250 quoting "held-out Adrianople +15"; e6af7e8 and 6439264 edited `scenarios/adrianople.json` in the main loop |
| Leuthen | 1f99e92 (named-target cavalry turns to meet horse within 250 m) was designed from a held-out Leuthen regression |
| Bannockburn | first committed inside a main-loop commit (e6af7e8, with the main loop's own edits); listed as contaminated by the review |

Re-gated on the 15 training battles only (24 seeds, adversarial review 2026-12-04): see
docs/research/audit/hillclimb_review.md and BATTLE_TODO.md for the horse-archer set C and loose_max_w verdicts.

Rules followed when building them:
- Shared components first (`libraries`); no inline `library` overrides were needed — every gap was
  filled with the closest shared component and recorded in the research note.
- Scripts contain only what commanders ordered (plans and conditional reactions), never outcomes.
- Bands come from the sources in `research/*.md` (cross-checked against Wikipedia and modern work),
  never from sim output. Where sources give no clock time, windows are marked as design estimates
  and the `event` weight is kept low.

Run: `cargo build --release -p battlesim-cli && heldout/eval.sh [runs]` (default 16 runs;
`VERBOSE=1` prints per-checkpoint output). Results are logged in `results.md`.

Generic gaps found while building (component level): cataphract / armoured horse-archer cavalry;
heavy composite steppe bow; testudo; medieval long-spear/pike block (schiltron); wagon laager
terrain; steep-banked burn; pike-and-shot unit/formation; matchlock musket; 17th-century artillery;
pistol cavalry; arrow resupply (mechanism).
