# Held-out validation set

Five battles the engine is **not** tuned against. They test whether mechanisms and shared library
components calibrated on the training battles (`scenarios/*.json`) generalise.

**Keep this folder out of the tuning loop.** Do not read scenario details, bands or checkpoint names
when changing the engine; the validator reports only mechanism-level findings.

| file | battle | why it is here |
|---|---|---|
| `scenarios/carrhae.json` | Carrhae, 53 BC | missile attrition by horse archers against a static square; feigned flight; cataphracts |
| `scenarios/adrianople.json` | Adrianople, 378 | wagon laager defence; an army attacking before it is deployed; returning cavalry hits a flank |
| `scenarios/bannockburn.json` | Bannockburn (day 2), 1314 | spear blocks advancing on cavalry; confinement by burns; misplaced archers |
| `scenarios/rocroi.json` | Rocroi, 1643 | pike-and-shot era (expected poor library coverage); wing cavalry victory and ride round |
| `scenarios/leuthen.json` | Leuthen, 1757 | oblique order: flank march round the enemy front, refused wing, cavalry counter-stroke |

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
