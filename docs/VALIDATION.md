# Validation methodology

The engine is validated against history, not tuned to it.

1. **Physical data comes from sources.** Frontage per man, rank spacing, step length and cadence, rate of
   fire, hit tables, loads and gaits are taken from drill manuals and the literature
   (`docs/research/data_audit.md`). They are never adjusted to make a battle come out right.
2. **Commanders' orders are scripted, outcomes are not.** Each scenario scripts only what generals told
   their troops: timing, formation, how many volleys, hold-fire range, pursue or keep order. Routs,
   deaths and collapses must emerge.
3. **Micro tests isolate one mechanism** against unit-level evidence, e.g. cavalry against a formed
   square, line against column, hoplites against sparabara, and light guns against a line.
4. **Battles are graded checkpoints** (A=3, B=2, C=1) from the research docs, evaluated by Monte Carlo
   (`battlesim eval <scenario> --runs N`, `scripts/eval_all.sh`).
5. **When a run diverges, trace before touching anything.**
   - `battlesim timeline <s> --seed N --trace "<unit>" --every 30` prints state and every morale-drain
     term per unit: L loss, S suppression, F flank, U unanswered fire, C contagion, A army, T fatigue,
     X shock.
   - Find which mechanism produced the divergence, and compare it with how real troops behaved.
   - Fix the model of that mechanism. Never move a constant to hit a checkpoint.

## Root-cause log (selected)

| Symptom | Root cause | Fix |
|---|---|---|
| British line at Cowpens collapsed into overlapping blocks; 450 muskets on one company | Every element homed on the centre of its nearest enemy | Lines advance along their axis with limited incline; troops engage the enemy in their frontal corridor |
| Parallel lines felt outflanked | Flank aspect = any enemy centre beyond my end | Flank only if the enemy is more beside than ahead of the end, is oriented on that flank, and the flank is uncovered; aspect judged at the touching point, not the centre |
| Continentals shot down without replying | Hold-fire order never lifted | The order is for an approaching enemy; it lifts once a halted enemy's fire is costing men |
| Rallied / pursuing units idled for the rest of the battle | Rally and pursuit end set Hold or Rally | Units return to their command's standing order |
| Army "broke" when militia ran as planned | Army break counted heads | Weighted by military value; threshold scaled by the C-in-C's resolve |
| Spent men outran pursuers | Running speed only halved at full fatigue | Running draws on a reserve that fatigue depletes |
| Thin lines "broken through" every tick | A line pushed back evenly counted as breached | Common-mode push is giving ground; a breach needs disintegrating order (cohesion) while driven in |
| Wide lines collapsed against several narrow blocks | Every melee pair applied whole-body push, cohesion and fatigue | Effects are weighted by the engaged share of the front |
| Envelopment everywhere along a line | Overhang formula inverted; counted files already engaged with neighbours | x's files beyond y, only where that stretch is free |
| Splitting an army into smaller elements made it more fragile | Contagion counted rout events | Contagion = the distance-weighted fleeing fraction of visible friendly men |
| Armoured men-at-arms broke under arrows that bounced off | Suppression ignored harm | Suppression scaled by penetration |
| Ancient heavy infantry broke before contact | Gunpowder-era contest of nerve | Close-order shielded bodies usually collided; pike hedges daunt frontal attackers |
| Whole columns surrendered to a company; Spartans surrendered | Surrender ignored force ratio, era and culture | Surrender needs a locally superior enemy; quarter varies by era; elite motivated troops resist; mounted men only when ridden down |
| Routers ran to the map edge forever | Fleeing had no notion of safety | Fugitives stop once out of danger; broken units re-form slowly around surviving officers |
| Columns arrived with zero cohesion after crossing crops | Terrain disorder accumulated without limit | Disorder pulls cohesion toward a ground-set level; officers keep re-dressing the ranks |
| Roman maniples at Pydna tore apart under the phalanx's push | Being driven back by an intact pike hedge was treated as being crushed shield to shield | The points keep the bodies apart: the loser gives ground without compressing its ranks |
| Theban 50-deep column and Sacred Band routed at Leuctra with ~0 losses | Flank/rear fear was the same whatever the size of the threat; an overlap counted as a rear attack at once | Flank fear weighted by threatening men / my men; rear threatened only once the wings have curled round the body's depth |
| Fatigue was a per-pace constant blind to heat, armour placement, ground and recovery | No physiology | `physio.rs`: Pandolf energy cost, limb-borne armour (Askew), combat cost, critical power / W', slow endurance store, ISO 7933 heat balance, dehydration |

Mechanisms added from the conduct research:

- the company officer/NCO cadre, targeted by marksmen
- controlled volleys degenerating into fire at will
- men leaving the ranks with wounded
- surrender as a decision of trapped, spent men
- strongpoint garrisons

See `docs/research/combat_conduct.md` and `docs/research/conduct/*.md`.

## Open regressions

- Agincourt (61.7% -> 47.4%) and Pydna (39.9% -> 31.0%) after the physiology model: speed and effort are
  decoupled, so mud slows men without tiring them (Pandolf's cost per metre vanishes at low speed;
  Lejeune 1998 shows it stays high on yielding ground). Fix: ordered pace sets the effort, speed is what
  that effort buys given load, ground and slope, plus a sinkage cost per metre (research in progress:
  `docs/research/params/soft_ground_energetics.md`).
