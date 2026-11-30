# Carrhae (held-out) forensic report

Confidentiality: mechanisms and categories only; no checkpoint values, coordinates, thresholds or
scenario numbers. Patch: /tmp/claude-0/carrhae.diff (engine only, no heldout/ files).

## 1. Decisive factors in the sources
Plutarch, Crassus 23-28; Cassius Dio 40.21-24; modern: Sampson (2008), Sheldon (2010), Bivar (CHI 3.1).
1. Roman hollow square, cavalry with the cohorts (Plut. 23).
2. Surena's mailed horse first threatened a charge, saw the depth of the formation and drew off; the
   horse archers enveloped the square (Plut. 24).
3. The light-armed sally was driven back by arrows into the ranks, spreading fear (Plut. 24).
4. Arrows fired from beyond reach for hours; Romans struck whether they stood or charged; the
   Parthians shot as they fled (Parthian shot); foot could never come to grips (Plut. 24; Dio 40.22).
5. Arrow resupply from a camel train dashed hopes that quivers would empty (Plut. 25).
6. Combined-arms dilemma: when the Romans closed up against arrows the lancers charged, when they
   opened out the archers shot (Dio 40.22); the mailed horse pinned them into a narrow space (Plut. 27).
7. Publius' sortie (Gallic horse, archers, cohorts) lured by a feigned flight, surrounded in dust,
   shot down; Gauls beaten by armoured lancers, heat and thirst; Publius killed, ~500 taken (Plut. 25).
8. Publius' head displayed: Roman morale collapse, but the square held until night (Plut. 26-27).
9. Night ended it; Parthians withdrew; Romans abandoned ~4,000 wounded and the field in the night
   retreat (Plut. 27-28). Parthian losses negligible throughout.

## 2. Sim vs narrative (default engine, then horse-archer set)
Default engine, first divergence within the first quarter-hour: horse-archer bodies close to the
square, are touched by cohorts and light infantry, "line broken through" repeatedly, rout and are
ridden/run down. Parthian army breaks before midday in all runs; Parthian loss ~half the army,
almost all "pursuit"; Roman losses ~1-6%, fire casualties a few hundred; Romans win 16/16.

Root causes found (traces, single seeds; pod 16 runs):
- (b) BUG – rigid-bar rotation: a loose body is a box hundreds of metres wide and a few metres deep
  (default loose depth). When it turns to ride off or fire, its footprint rotates about its centre and
  its far end sweeps through the enemy line; contact is created by turning alone (no clearance check
  on rotation). This, not foot speed, put the swarm into melee in the first minutes.
- (a) the loose swarm is represented as a two-deep line, so its ends brush the enemy while its centre
  keeps the stand-off distance.
- (a) ha_evade reacted to foot only; close-order enemy horse (sallying Roman squadrons) rode the swarm
  down, and the swarm cantered (not galloped) away from horse.
- (a) once touched, horse archers fought it out; foot could pin and "breach" them; a foot charge
  arriving within the decision distance could make them "break before contact" (rout) instead of
  riding off.
- (b) BUG – the army commander's post is the median of his command plus a fixed offset to the rear.
  For an army that surrounds its enemy that point lies next to (inside bowshot of) the enemy: the
  C-in-C is wounded/killed in many runs and his death breaks the army.
- (a) feigned flight always ended in a shock charge; horse archers turned and charged the pursuers in
  melee instead of shooting them down while the heavy horse charged.
- (a) constant unanswered-fire dread drained cohorts to rout within the first hour at negligible loss
  (unans_harm_k addresses this).
- (a) no cataphract type: shared armoured lancer loses to cohorts and is ridden down by Roman horse;
  no protection-vs-light-horse effect for the fight with the Gauls.
- (a) no morale shock for a displayed atrocity / the commander's son killed on the rest of the army.
- (a) no arrow-resupply mechanism (ammo multiplier proxy), no testudo/closing-up choice, hence no
  combined-arms dilemma (closing up vs arrows makes dense targets for lancers and vice versa).
- (a) a mixed detachment ordered to attack with pursuit splits: its horse gallops after the feint,
  its foot and archers are left behind, so the sortie is not destroyed together.
- (a)/(c) winner adjudication when neither army breaks: key zones then relative loss fraction; "held
  the field until dark, abandoned it in the night" is not representable.
- (c) scenario setup categories: horse-archer bodies left at the formation's default (shallow) depth,
  giving each body a frontage several times the face it attacks; the defending main body has no
  standing order and its leader's initiative launches the whole square (foot and horse) out at the
  swarm (sources: Crassus held his square except the light-troop sally and Publius' sortie); the
  attacking side's armoured lancers have no order before the sortie (sources: they threatened first,
  and charged when the enemy closed up); cataphracts represented by a medieval knight component.

## 3. Horse-archer switch set (ha_standoff, ha_evade, ha_shot, ha_flank)
Pod 16 runs: 45.2 -> 42.5 (Romans win 16/16). It removes the riding-in to point-blank but not the
rotation sweep or cavalry catches; horse archers still lose ~60%. With unans_harm_k 0.75: 42.2.

## 4. General fixes (new Tuning switches, default off) — see diff
- loose_turn_clear=1: a loose body does not swing its footprint into an enemy it is clear of.
- swarm_front_m=200: loose mounted skirmisher swarm drawn deeper, not wider, past that frontage
  (area kept).
- ha_evade_cav=1: horse archers also ride clear of close-order horse (wider reach, at the gallop).
- ha_disengage=1: horse archers touched by foot only ride out of it; foot charges do not rout them.
- feint_shoot=1: horse archers ending a feigned flight wheel and shoot (skirmish) instead of charging.
- leader_post_clear=400: a rear-post commander takes the first clear post (behind median, median, one
  of his own bodies), else the one farthest from the enemy.

Measured on the held-out battle (pod; fidelity, historical-winner wins):
| variant | runs | fidelity | par wins |
|---|---|---|---|
| default | 16 | 45.2 | 0 |
| HA set | 16 | 42.5 | 0 |
| HA + loose_turn_clear | 16 | 49.7 | 0 |
| HA + loose_turn_clear + unans 0.75 + ha_evade_cav + leader_post_clear | 16 | 52.6 | 0 |
| HA + all six | 4 | 77.7 | 1/4 |
| HA + all six + unans 0.75 | 4 | 76.5 | 1/4 |
| HA + five (all but leader_post_clear) | 4 | 72.6 | 0/4 |

Ablation from HA + all six (4 runs, 77.7): without loose_turn_clear 50.3; without ha_disengage 59.4;
without swarm_front_m 64.7; without ha_evade_cav 66.7; without feint_shoot 71.4; without
leader_post_clear 72.6. Every switch contributes; the rotation-sweep fix is the largest single one.
Mechanism-level effect (single-seed traces): no first-minutes melee; Roman fire casualties up several-fold;
the Parthian army no longer breaks in most runs; the C-in-C is no longer hit; remaining Parthian losses
are cataphracts and swarms caught by sallying horse.

Training battles (4 runs each, noise +-5; base / HA / HA+six+unans / six only):
| battle | base | HA | HA+five | HA+six+unans | ltc only | lpc only | six only |
|---|---|---|---|---|---|---|---|
| agincourt | 79.8 | 80.3 | 80.3 | 70.0 | 79.8 | 75.1 | 75.1 |
| austerlitz | 85.0 | 80.3 | 83.0 | 68.2 | 77.2 | 80.5 | 73.5 |
| cannae | 72.4 | 68.0 | 70.0 | 72.5 | 66.8 | 67.9 | 74.4 |
| cowpens | 79.7 | 80.2 | 80.0 | 77.2 | 79.5 | 76.3 | 78.0 |
| cynoscephalae | 79.9 | 74.1 | 74.7 | 81.8 | 73.6 | 73.4 | 82.3 |
| gaugamela | 82.0 | 82.5 | 73.7 | 80.1 | 77.7 | 81.6 | 75.7 |
| hastings | 72.4 | 72.4 | 72.4 | 68.2 | 72.4 | 71.4 | 71.4 |
| hydaspes | 63.6 | 68.5 | 79.2 | 75.6 | 62.2 | 65.0 | 63.9 |
| leuctra | 53.0 | 54.7 | 54.7 | 54.5 | 53.0 | 51.5 | 51.5 |
| marathon | 73.5 | 73.5 | 73.5 | 68.1 | 73.5 | 72.1 | 72.1 |
| pharsalus | 56.7 | 56.5 | 56.6 | 54.3 | 51.4 | 66.9 | 75.5 |
| pydna | 79.0 | 79.7 | 81.5 | 84.7 | 82.3 | 82.5 | 81.0 |
| thermopylae | 74.7 | 74.7 | 74.7 | 70.3 | 74.7 | 74.0 | 74.0 |
| waterloo | 73.5 | 73.1 | 72.8 | 75.6 | 70.9 | 74.6 | 71.0 |
| zama | 82.8 | 82.8 | 82.3 | 79.9 | 84.4 | 86.5 | 82.8 |
| sum delta (real) | 0 | -6.7 | +1.4 | -27.0 | -28.6 | -8.7 | -5.8 |
| micro HA vs square | 79.5 | 100 | 100 | 100 | | | 94.1 |
| micro HA vs legion | 51.6 | 100 | 100 | 100 | | | 51.6 |
| micro camel resupply | 78.0 | 84.2 | 67.6 | 87.5 | | | 62.7 |

(HA = ha_standoff/evade/shot/flank; five = loose_turn_clear, swarm_front_m, ha_evade_cav, ha_disengage,
feint_shoot; six = five + leader_post_clear; unans = unans_harm_k 0.75. All 4 runs per cell per the
pod policy -- deltas under ~5 per battle are noise; confirm at 16 before adopting.)
Reading: HA+five is neutral-to-positive on training battles (Hydaspes up strongly, Gaugamela down,
camel micro down) and +30 on the held-out battle; leader_post_clear and unans_harm_k cost on training
battles (Agincourt/Austerlitz) and should stay off; loose_turn_clear alone is noisy-negative on
battles with foot skirmishers (consider limiting it to mounted bodies).

## 5. Remaining gaps
- Parthian losses still far above sources: cataphracts (shared knight type) are destroyed attacking
  cohorts and by Roman horse; some swarms are still caught by sallying horse.
- Sortie not annihilated: detachment splits (horse runs after the feint, foot stays near the square).
- No son/atrocity morale shock, no testudo/closing-up dilemma, no arrow resupply, no night mechanic;
  winner rule cannot express "held until dark then abandoned".
