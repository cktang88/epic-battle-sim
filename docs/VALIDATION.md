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
| Mud slowed the French at Agincourt without tiring them | Speed and effort were separate models: a hand-set mud multiplier slowed foot troops, and Pandolf's cost per metre vanishes at low speed | Ordered pace sets the effort (march 0.40, quick 0.55, charge 0.90 VO2max); speed is what that buys given load, ground, slope (`physio::effort_speed`); yielding ground adds a cost per metre (Zamparo 1992 sand fit); the foot mud multiplier is removed |
| Archers already locked in melee "broke before" a second charge | The pre-contact nerve test ran on bodies already in contact | A body locked in melee is not receiving a charge: the newcomer adds weight to the fight (charge_nerve.md) |
| Pydna: disordered phalanx still out-pushed the maniples; Paullus' maniples hit the pikes frontally | Depth added push regardless of order; the exploit order was a plain frontal attack | Depth pushes only through closed files (`files_intact`, the same measure as the pike hedge); `seek_flanks` orders send unengaged maniples into intervals at exposed flanks (Plutarch Aem. 20.4, Polybius 18.31-32) |
| Hydaspes: Porus' son's chariots charged the phalanx at 07:02 | Scenario put the infantry abreast of (ahead of) the cavalry | Foot start behind the horse and follow slowly (Arrian 5.14) |
| Hydaspes: Coenus arrived behind empty ground | His order was a fixed point; the Indian right horse had ridden off west | He follows the Indian right-wing cavalry (Arrian 5.16: "keep close behind the barbarians") |
| Enemies pressing into a body counted as attacking its rear | `aspect_of` called any point behind the centre line "Rear", even inside the body's own depth | Rear only behind the rear rank |
| Trampled, orderless crowds caused flank/rear panic at full head count | Threat weight counted men, not fighting power | Threat weighted by `fighting_order(cohesion)`, the same factor that scales melee power |
| Cynoscephalae left phalanx column marched into the Roman elephants | sub-commands of a Line/Lines/Echelon parent were given Keep, which rotated their march column to face the enemy | sub-commands form Line on their natural-width share (command.rs distribute) |
| Cynoscephalae right phalanx: inner end broken alone, whole wing cascades before the rear attack | (1) elements turned toward the Roman left without wheeling the line, so the wing advanced as a 130 m echelon; (2) each contact-flicker re-wheeled the block toward the pushed-back maniple (turned 32-deep blocks ~90°); (3) targets behind the front rank were chosen and caused about-faces | dressing on the line (no oblique with a neighbour abreast; a body ahead checks its pace); no wheel while in hand contact; follow-up steps straight; front-target choice penalises enemies behind the front (line_dressing.md) |
| Agincourt English losses 70-90%; English line sallies and breaks | a `limited` pursuit doctrine counted as an order to pursue for bodies holding a defensive line, so Camoys' men-at-arms chased the routed French horse 130 m into the crossbows' flank | a holding body follows up only a foe it was fighting; other pursuit is ill-discipline (temptation) only |
| Hastings fyrd breaks before charges taken "in flank" at first contact | the pre-contact nerve test used the raw box aspect at 25 m: an attacker just beyond a narrow element's width read as Flank (x1.6) though the neighbour's front covered it | one shared `line_aspect` (a flank resting on an adjacent friend is two fronts) used by contacts, the nerve test and impact |
| Thermopylae: Hydarnes never takes the Greeks in the rear | scenario bug: the column's move target (2800,640) lay outside the `greek_rear` zone that triggers its attack, so it halted on the hillside | move target on the road inside the zone; descent starts with Xerxes' attack, since Hdt 7.225 puts the Immortals in the rear after the sortie |
| Thermopylae: dismissed allies cut down; Greek army counted broken | out-of-bounds counted as an impassable obstacle, so bodies leaving the field were deflected along the map edge and never exited (and met a straying Immortals block) | the map edge is an exit for bodies leaving the field or fleeing |
| Cowpens British losses 98% once fugitives could leave the map | the loss checkpoints counted men who ran off and escaped (`dispersed`) as losses; historical figures are killed + wounded + captured | `cmd_losses`/`side_losses` count casualties (K+W+C); morale's army-break and leaders' caution still count every man gone from the ranks |
| Gaugamela: whole Persian army deployed with its back to Alexander | scenario bug: Persian units at facing 0 (north) while the Macedonians stood to the south; every engagement struck them in flank/rear, which had kept Macedonian losses low | Persian facings 180. Score dips (79->77) because Macedonian losses rise to ~2,000 (pursuit of routed Macedonian units + horse-archer fire): the old score rested on the bug |

Mechanisms added from the conduct research:

- the company officer/NCO cadre, targeted by marksmen
- controlled volleys degenerating into fire at will
- men leaving the ranks with wounded
- surrender as a decision of trapped, spent men
- strongpoint garrisons

See `docs/research/combat_conduct.md` and `docs/research/conduct/*.md`.

## Open regressions

- Cannae: the Romans die almost only in the pursuit (melee deaths ~700 of 64,000), whereas Polybius has
  them "killed where they stood". Missing mechanism: men compressed and pressed on several sides cannot
  defend themselves (shield, footwork); today crowding only reduces their attack. Needs a sourced
  model of crush/compression before implementing. Some of Cannae's earlier score rested on the
  rear-aspect artefact fixed above.

- Agincourt: the French now cross the mud at 0.3-0.5 m/s (supported) but arrive only moderately tired.
  Candidate causes (closed visors restricting breathing, the press of following ranks, hurrying under
  the arrows) have only judgement-level values so far (`armour_breathing_press.md`); not implemented.


- Cynoscephalae: the inner (left) end of Philip's right is open. Legio II's eastern maniples wheel
  onto it and the wing breaks before the tribune's rear attack. The scenario forms Nicanor's left
  about 1.4 km east of it. Polybius says nothing explicit about a gap or overlap
  (`conduct/cynoscephalae_geometry.md`). Livy 33.8-9 and Hammond 1988 are still unread. Do not
  move the wings until a source places them.



- Hydaspes: Indian archery inflicts 470-840 Macedonian casualties even in winning runs. The
  candidate cause is that the long bows were braced on slippery wet ground (Curtius 8.14.19, from
  memory). The weapon's `rain_misfire` follows falling rain, not ground wetness. Curtius 8.13-14 was
  not retrievable (Thayer has only the Latin; Gutenberg and attalus returned 503). Implement once
  the text is read.
- Thermopylae: Persian archery kills only ~10-50 Greeks. Formation `fire_ranks` applies to bows as
  well as muskets (2 ranks in deep_mass). The evidence for how many archer ranks shoot over the
  front is weak (`archery_in_depth.md`: Arrian *Ektaxis* puts one archer rank behind 8 heavy ranks;
  9 Persian archer ranks is a single secondary claim). Left unchanged.


## Scoring (from this session)

The pass-rate (share of runs in which each checkpoint's value falls inside its historical band)
treated a near miss and a 10x miss alike, and it was noisy (about ±10% at 16 runs). The eval now
also reports:

- **closeness**: per checkpoint and run, 2^-error. The error is the log2 distance outside a
  loss/ratio band, minutes outside a time window / 30, metres beyond a position tolerance /
  tolerance, 2 for an expected event that never happens, and 1 for a forbidden event or a yes/no
  miss (`World::check_err`).
- **battle fidelity**: closeness averaged within each aspect (objective, position, event, losses,
  leaders) and weighted by the battle's `grading`. The weights come from what the sides were
  fighting for. At Thermopylae the Persians' aim was the pass, not sparing men.

New check types: `Position` (a command's centre at a time, within a tolerance) and `Losses` with
`count: killed|captured` (prisoners).

## Melee tempo (highest-order open problem)

Instrumentation (`melee lethality` in `battlesim run`) shows formed melee killing 0.003-0.013 per
engaged man per minute. That is 10-30x the research figure (0.0003-0.0006, `melee_dynamics.md` 9;
Sabin: victors lose at most ~5% over hours). Total engaged man-minutes are ~10x too few: Hastings
logs 39k, against ~500k for a 700 m wall fighting 6 h. Battles are decided by morale in minutes,
and per-minute lethality compensates. Changes to one keep exposing the other.

- Push to disorder: losing a push costs 0.3 cohesion/min x magnitude, which totals full disorder after
  ~35 m driven back. With melee now at the research lethality, this unsourced constant decides
  Thermopylae (Persian divisions rout in a minute with ~0 losses) and Cannae (Gauls). The evidence
  is qualitative only (`ground_given.md`). Polybius 18.25 has the Roman left driven downhill "at a
  slow pace", yielding "in good order"; Britannica has the Cannae crescent fall back without
  breaking. No metre or minute figure exists, so the constant is unchanged pending a sourced model
  (e.g. disorder tied to drill/depth and to whether the retreat is controlled).

## Doctrine library (generalisation)
Doctrine is now a library component, like weapons and unit types. Era libraries carry named,
sourced presets (`doctrines` in crates/sim/data/*.json): hoplite_phalanx, spartan_phalanx,
macedonian_phalanx, roman_manipular, roman_triarii, persian_archer_line, persian_levy_driven,
longbow_archers, crossbow_line, shortbow_archers, french_column_assault, british_line_1815,
russian_1805, british_awi_rush, continental_line. A command writes `{"preset": "...", ...overrides}`;
presets can chain. 42 inline doctrines were replaced; every battle's run is byte-identical
(seed 3), so this is a pure refactor. Fixed with it: merge now carries `controlled_volleys`,
and `auto_square`/`reverse_slope` are tri-state so a child (Hougoumont, La Haye Sainte) can
switch an inherited `true` off. Pursuit stays per command: it is an order, not a drill.

## Held-out set
A separate agent owns 5 held-out battles in heldout/ (different eras and tactics from the
training 14). The main session does not read those scenarios or their bands; it receives only
mechanism-level reports of why the engine fails to generalise.

## The press (fugitives blocked by formed friends), 16-run suites
Gains: Zama 65.7->89.5, Agincourt 61.8->66.3, Austerlitz 78.1->81.5, Cynoscephalae +2.8,
Gaugamela +2.1. Losses: Cannae 86.9->80.7, Hydaspes 81.0->75.0, Hastings 72.0->68.3, Pydna -2.6.
Kept: it is a physical constraint (a formed close-order body cannot be run through), and the
net is positive. Open: why Cannae drops, since the encircled Romans' inability to flee is
exactly the press.

### Cross-check batch 2 (Agincourt, Zama, Pydna, Waterloo)
Applied: description/band mismatches, overstated grades (A->B where Wikipedia gives no time),
Zama cavalry rout window to 07:42 (40 min after the 07:02 charge), Pydna break windows widened
to 16:00, Waterloo French casualty min to Barbero's 0.36. Open (strength changes, need modern
OOB sources): Waterloo under-strength (Wellington -20%, Prussians -30% vs infobox), Cannae
Roman light infantry 6,000 vs 15,000, Gaugamela Macedonian infantry 33,600 vs ~40,000, Zama
elephant count (80 vs 20 units).

### Held-out baseline (2026-11-29, 5 battles, 16 runs): mean fidelity 62.5%
Three of five are won by the wrong side; the one manoeuvre battle scores 90.7%. Mechanism-level
failures reported by the held-out agent, ranked (this is the generalisation backlog):
1. Casualties come almost only from pursuit; formed melee kills tens of men, so attrition,
   crush, last-stand and costly-repulse battles cannot be reproduced (5/5). The killed:wounded:captured split is off by 2-3x.
2. Mounted skirmishers cannot keep a stand-off: evasion only vs non-skirmishers at 70 m;
   light horse cannot disengage from melee; pursuit kills ignore speed difference (2/5).
3. Obstacles (walls, wagons, stakes) protect only a body whose centre is on the cell (2-3/5).
4. Fire is never masked by friendly bodies (rear lines shoot through the front) (3/5).
5. Gunpowder constants are Napoleonic-only and reused for every era (pike-and-shot).
6. Being pressed against water or bog has no effect (no crush, drowning, blocked flight) (2/5).
7. Night only cuts visibility; armies never disengage at dusk (3/5).
8. Bug: an `immediate` t=0 order on a command with an `initial` order is lost when its
   elements rejoin after evasion or pursuit (they revert to Hold).
9. No combined pike-and-shot body.
Overfitting signs: per-scenario `army_break` (0.4-0.97) acts as an outcome knob; the
pursuit-driven loss model suits a rout-heavy training set.

### Melee geometry vs Polybius 18.29-30 (melee_mechanics_ancient.md)
Checked: sarissa phalanx 0.9 m/man and 5 ranks of points (engine 1.0 m, 5 ranks); hoplite 0.9 m
(engine 0.9). Open: Roman 6 ft (1.8 m) per man incl. a 3 ft interval, one Roman facing 10 pike
points (engine manipular 1.0 m). Not changed yet: widths are files x file_w, so 1.8 m widens every
maniple 80% and alters Cannae/Pydna/Cynoscephalae deployments; and the figure is debated (open
fighting order vs closed). To test as a separate experiment, checked on the held-out set.
Also open from Vegetius 1.12 / Polybius 2.30-33: thrust kills more than cut (gladius/spear vs
Gallic long sword); killed share of melee casualties ~11% in a stand-up fight (Ilerda) vs the
engine's unsourced 30%.

## Principle: outcomes are emergent, never scripted
How long a front holds, when a body breaks, how many die in melee: none of these may be set per
battle. Scenarios give only what history fixes -- ground, weather, orders of battle, troop types,
leaders, the commanders' orders. Durations from the sources (Vegetius 3.9: 2-3 h; Caesar BG 1.26,
BC 1.47: 5-6 h; Sabin) are YARDSTICKS to test the emergent result against, not inputs.
Known violation to remove: per-scenario `army_break` (0.4-0.97) is an outcome knob; it must be
derived from the army's composition, cohesion and command (held-out report, overfitting sign 1).
Research in progress for the morale model: combat_psychology.md, civ_era_morale.md,
collapse_triggers.md, contact_durations.md.

### Ground given (Cannae crescent) and scripting rule (owner, this session)
Rule: fixed times only for orders a commander actually gave (pre-battle plan or an order in battle,
with a source); anything unordered (routs, rallies, returns from pursuit) must emerge. Audit of all
script entries in progress (docs/research/script_audit.md).
Cannae trace showed the Gallic centre never gave ground: (1) a Hold body pushed back walked straight
back to its slot; (2) the shove was decided pair by pair, so one Gallic block pressed by three Roman
bodies (the deepened, compressed legions, Polybius 3.113) matched each singly; (3) being pushed cost
cohesion even with open ground behind. Fixed: ground given moves the hold position; pressure on a
front is the total of all enemies pressing it (last tick's sums); being driven back costs cohesion
only when cramped (a friend pressing forward behind, or impassable ground) -- otherwise it is
orderly giving of ground (Polybius 2.68-9 via Sabin p. 7; BG 1.25). Result: the crescent gives
~280 m over ~2 h and stays Steady (seed 1).

### Pharsalus (new, 48 BC) -- reserves, fourth line, plans as conditional orders
16 runs: Caesar wins 10/16, fidelity 82.6%. Plans executed as written: Pompey's foot stood to
receive the charge; Labienus' horse charged as the lines met; Caesar's six cohorts met them and the
squadrons refused or broke; the third line was held ~40 min then committed. Without the fourth line
Pompey wins 8/8 -- the battle turns on it, as Caesar says (BC 3.94). Open, mechanism-level:
- cohorts break ranks to pursue although their pursuit doctrine is "never" (bug to trace);
- routed horse rallies within minutes; sources have it fleeing to the hills (rally rules);
- veterans gain no real edge over a 2:1 enemy (experience/quality weighting);
- missing: concealment of formed infantry, army commander leaving the field with morale effect,
  camp assault / next-day surrender (captures), Gallic/German and mixed eastern horse unit types.

### Cells phase 1: depth bands (merged NEUTRAL)
Front band fights, tires and takes frontal melee casualties (rear men step up); rear band takes
the fear terms (flank/rear threat, unanswered fire, contagion) and dissolves first, shedding men
to absent; the front feels its rear leaving (du Picq l. 2948-50). Test: scenarios/tests/rear_dissolves.json.
With provisional constants (band_fear_k 2.0, step 4 s, relief 240 s/drill) training fidelity
(compare.sh, paired 4-6 runs) fell 71.4 -> 68.7 (Pharsalus +7.8, Hydaspes +6.1; Agincourt -16,
Thermopylae -9.5, Gaugamela -9.1, Austerlitz -8.1). Merged with neutral defaults (bit-identical to
before); bands-on to be judged on the held-out set and the source yardsticks, not tuned to training.
Open: Marathon is 41.7 on main (was ~73 before the bout/ground/script changes) -- regression to trace.

## Cells phase 2a: re-facing cells (second front), lateral morale; scoring fix; bands on (2026-11-30)

**Scoring fix.** A `never` checkpoint with a time window (`"never": true, "to": "09:30"`) was scored
as "never at all". It now means "not within the window", with an error that grows the deeper inside
the window the forbidden event falls. Affected checkpoints: Cannae `crescent_holds`, Gaugamela
`wings_hold_first(_r)` and Austerlitz `przybyszewski_late`. Training suite +2.7 summed.

**Depth bands: briefly ON, reverted to NEUTRAL.** The training suite showed +10.4 summed over 22
scenarios, but the bands' own micro test (`rear_dissolves`, +29.3) carried that sum. Over the 12 real
battles, bands on came to about -20: Gaugamela -12.1, Austerlitz -9.8, Agincourt -9.5, Thermopylae
-7.1, against Hydaspes +12.6 and Pharsalus +12.4. Held-out run 4: Rocroi +4.1, Leuthen +3.5, ancient
battles neutral. Lesson: report real battles and micro tests separately. `rear_dissolves` now turns
bands on in its own tuning.

**Re-facing cells (merged OFF, `second_front_k` = 0).** End segments wheel to meet a flank threat and
the rear ranks face about to meet one behind, up to four fronts at once.
- Capacity per formation, from `docs/research/params/second_front.md`:
  - manipular 1.0: BG 1.25 "faced about ... in two divisions", BG 2.26 "double front" [V];
  - sarissa phalanx 0: Polybius 18.30 [V];
  - hoplite 0.15: Xenophon Lak. Pol. 11 drill before contact; Mantinea shift failed (Thuc. 5.71-73);
  - linear infantry 0.6: Dundas 1788 "refusing a wing".
- Wheel rate: Dundas's wheeling pace of 120 paces of 30 in. a minute gives about 1 s per metre of
  segment width.
- A body in contact on three sides cannot re-face (Polybius 3.116).
- Micro tests `second_front_legion` and `second_front_phalanx`: the legion lasts 10-19 min after
  flank contact (4 min with re-facing off); the phalanx breaks in about 6 min.
- On the training suite (6 runs, vs off):

  | Battle | Re-facing free | With turning cost 0.1 |
  |---|---|---|
  | Cynoscephalae | +12.1 | +10.6 |
  | Hydaspes | +8.7 | +3.5 |
  | Cannae | -14.9 (Romans win) | +11.0 |
  | Pharsalus | +9.1 | -24.7 |
  | Leuctra | +2.2 | -12.0 |
  | Sum | +16.4 | -25.1 |

  The "turning cost" is cohesion lost by cells that turn while the front is in melee (Polybius
  3.116: "no longer in line, yet singly, or in maniples").
- Open question: whether a body pinned in front can re-face at all, and at what cost. The sources
  draw the distinction. At Bibracte it was the uncommitted third line that faced about (separate
  elements in the engine). At Pharsalus and Cynoscephalae, pinned bodies taken in the rear broke.
  At the Sabis, pinned legions did form a double front. Not tuned to the training set; to be judged
  on the held-out set.

**Lateral cell morale (merged OFF).** `seg_fear_k`, `seg_diffuse` and `seg_breach_shock` (all 0):
- flank fear lands on the segments at that end;
- morale spreads between neighbouring segments;
- a breakthrough shocks the segments it went through;
- a segment below the rout threshold sheds its files, so the line shortens.

**Perf.** Waterloo 111 s -> 20 s, Cannae 9.5 -> 7.6 s, bit-identical results. Tools: `BSIM_PROF=1`
phase table, pprof flamegraph (`--features prof`, `BSIM_PPROF=`). Heavy suites run on the RunPod pod
(`scripts/runpod/`).

## Seed noise: 6 runs are not enough for decisions (2026-11-30)
Same engine, 6 runs vs 12 runs: Pharsalus -13.1, Hydaspes -10.9, Leuctra +6.3, others within ±3.
These battles are bimodal: the winner flips by seed, so a 6-run score mostly reflects which seeds
flipped. Mechanism decisions are now judged at 24 runs on the pod, reporting real battles and micro
tests separately. Earlier 6-run deltas (bands, re-facing) are re-measured at 24 runs.

## Engine bug round 3 (fog, fugitives, frontage, support, flank threat)

24-run pod suites, real battles only; deltas are against the run before each change.

Adopted:
- **Fog and darkness limit perception** (previously they only reduced fire): Austerlitz +8.3, Cynoscephalae +3.8.
- **Named-target cavalry still meets enemy horse riding at it within 250 m.** Fixes the held-out Leuthen regression.
- **Fugitives blocked by an enemy body look for a way round** (only friend-blocked ones did): −6 summed. Routers no
  longer freeze in contact and die there; the lost kills point to the beaten side's abandoned wounded (open, below).
- **Bug hunt 1 fixes:**
  - a leader whose command is in flight goes with its largest body;
  - initiative waits while the script still holds an order for the command;
  - at time-out a key zone counts only for a side standing in it.

  Net +0.6.
- **`support_lateral`:** a supporting friend must stand behind our frontage. Before, any friend 30 m back counted,
  so a ragged line abreast "supported" itself. About +14 summed; every ancient battle rose.
- **`attacker_era_k`:** pre-gunpowder heavy foot without missiles rarely falters short of a charge (Hdt 6.112).
  Before, faltered hoplites would "halt and open fire" with no missiles. +2.2.
- **Checkpoint fixes** (each failed by construction):
  - Cynoscephalae tribune target corrected;
  - Philip/Flamininus checks test the leader's position (`leader: true`);
  - Thermopylae sortie checked after the march;
  - a routed command is located by its fugitives.
- **`LeaderSpec.with`:** a front-leading general's planned post (Philip with the right wing, Polybius 18.24).
  Cynoscephalae 79.9 → 83.0 at 8 runs.

Measured, not adopted (switches default off):
- **`x_contact_cap=2`** (per-face free-front cap): −15 summed. Pydna −20.1 and Cynoscephalae −5.5; Hydaspes,
  Gaugamela and Hastings up. Needs a frontage model that keeps the maniples' exploitation of phalanx gaps.
- **`flank_closing`:** Pharsalus +28.2 and Thermopylae +6.4, but Agincourt −16.1 and Cannae −8.2. Pharsalus routs come
  from Pompeian cohorts standing in Caesar's 32 m cohort intervals. The rule needs to tell real threats from spurious ones.
- **`x_c`** (leader stays with his fighting body): +14.9 summed, but Philip died in 94% of runs. Refined to leave a body
  that breaks (Polybius 18.26); re-testing.
- **`field_wounded_k`, `foot_pursuit_k`, `x_a`, `x_evade`:** within noise.

Open, largest deviations:
- **Marathon (39%).** The Persian wing blocks never break. Their push drain is cancelled by leader-aura recovery
  (unsourced `m_leader`), and contacts are intermittent under the bout model. The Greek taxis rout from flank-threat
  drain.
- **Agincourt.** English losses run at a median of about 29% against about 2-6% historically.
- **Leuctra.** Friendly stacking and frontage sharing.

Tooling: `run|timeline --snap F.jsonl` and `scripts/analysis/snap_summary.py` give per-command and per-element battle
records for analysis.

## Engagement state machine (`engage_k`, prototype, default off) (2026-12-09)

**What it is.** `World::engagements`: a lasting record per pair of enemy bodies in contact, keyed by
(lower id, higher id), so many to many. Two states, with timers for each:
- **Clash:** `melee_pair` runs as before.
- **Standoff:** the lines stand at the safety distance and stay contacts up to 2 x `bout_step_m` apart,
  so neither body marches or charges. No blows, no `push_tick`. A body whose contacts are all at
  standoff and that is not under fire counts as `quiet` for morale (Sabin, JRS 2000, p. 16: recovery
  happens at the safety distance). `engage_k 2` is a diagnostic in which standoff is not quiet.

**Transitions.**
- A record is created in Clash on first hand contact. It is dropped once the pair is out of contact,
  when either body flees, or, at standoff, when either body is ordered off.
- Clash -> Standoff: a lost bout (the loser steps back `bout_step_m`), or mutual exhaustion (each steps
  back `bout_step_m / 2`).
- Standoff -> Clash: a surge. The hazard per minute is 60 / `bout_lull_s` x max over the two sides of
  (1 - front fatigue) x (1 with an attack order, 0.5 without). The surging side closes the gap without
  a new charge.

It replaces the per-body `lull_left` gate, so a body resting from one fight can still be struck by
another. `battlesim run` prints the clash/standoff split and the bout-end gate breakdown.

**Knob off is bit-identical to main.** `run --seed 3` on all 15 battles and 49 micro tests matches
byte for byte, except the wall-clock line.

**Micro test** `tests/front_holds_hours`: two equal hoplite lines (4 x 500, 8 deep), both attacking,
no flanks, no relief, 4 h. Checks: no rout within 2 h, and under 5% killed per side at 2 h (Krentz
1985; Sabin p. 8; Vegetius 3.9). At 24 runs:

| | off | on |
|---|---|---|
| Score | 96.1 | 98.1 |
| Runs where a line breaks within 2 h | 8% / 25% | 0% / 0% |
| Killed at 2 h, median | 2.4% / 2.9% | 1.6% / 1.5% |

Seed 3, 4 h: off, North breaks at 10:01 with 21% killed. On, neither line breaks, 2% killed each;
clash share 42%, 114 surges.

**24-run suites, same seeds, same binary** (real battles and micro tests reported separately):

| | off | on |
|---|---|---|
| Real battles, mean fidelity (15) | 78.6 | 78.8 (+3.0 summed) |
| Micro tests, mean fidelity (49) | 95.07 | 95.14 (10 changed) |

| Battle | off | on | Battle | off | on |
|---|---|---|---|---|---|
| Agincourt | 81.1 | 83.9 | Leuctra | 76.3 | 74.7 |
| Austerlitz | 77.1 | 77.3 | Marathon | 85.2 | 86.2 |
| Cannae | 76.2 | 75.5 | Pharsalus | 81.2 | 85.2 |
| Cowpens | 67.2 | 71.6 | Pydna | 83.3 | 84.7 |
| Cynoscephalae | 78.3 | 74.1 | Thermopylae | 88.2 | 86.5 |
| Gaugamela | 82.3 | 82.7 | Waterloo | 81.1 | 81.9 |
| Hastings | 66.8 | 64.8 | Zama | 80.4 | 78.4 |
| Hydaspes | 74.8 | 75.0 | | | |

Micro tests that moved:
- Up: `front_holds_hours` +2.0, `triplex_vs_deep_line` +2.0, `melee_fatigue_lulls` +1.8,
  `push_column_line` +1.2, `front_reform_after_fight` +0.7.
- Down: `rear_dissolves` -3.1, `interp_reserve_behind` -1.2 (phys_facing), `interp_cannae_crush` -0.4.

**Seed 3, `battlesim run`, off -> on** (all for seed 3, so indicative only):
- Engaged man-minutes count clash only, so per-man lethality stays comparable. Austerlitz 504k ->
  677k, Waterloo 260k -> 340k, Leuctra 20k -> 41k, Gaugamela 28k -> 61k, Hastings 101k -> 89k,
  Cannae 213k -> 146k. Casualties per engaged man-minute barely move (e.g. Cannae 0.0191 -> 0.0192,
  Zama 0.0158 -> 0.0173).
- Melee vs pursuit casualties keep the same shape. The pursuit still dominates the beaten side
  (Cannae Romans 3,836 / 30,951 -> 3,242 / 45,196).
- Melee minutes before a rout (p50) move both ways: Pharsalus 15.9 -> 54.3, Leuctra 22 -> 30,
  Austerlitz 33 -> 62, Agincourt (en) 43 -> 9, Cannae 33 -> 21.
- Army-break times move by 30 min or less (Cannae 09:32 -> 08:57, Gaugamela 08:06 -> 08:55,
  Leuctra 14:11 -> 15:35).

**What was traced.**
1. **The battles' fronts are still mostly in clash: 51-85% of foot pair-time, against 42% in the micro
   test.** The bout-end gate split per clash pair-minute (Hastings, Pydna, Zama, Thermopylae, Cannae,
   seed 3):
   - 51-77% is free to step back. There the mean push magnitude is 0.13-0.45, so a bout lasts
     1 / (`bout_end_k` x mag) = 3-8 min against a fresh standoff of about 90 s (`bout_lull_s`). The
     clash share is therefore set by two PROVISIONAL, unsourced constants (melee_bouts_lulls.md: "lull
     length: not found"; flurries "brief", "minutes or even just seconds"). They were not moved.
   - The rest cannot step back: the loser is struck off its front (Pydna 29%, Thermopylae 31%), has
     no room behind (Cannae 26%), or the pair is not foot on foot. That is where Sabin puts the
     slaughter, as intended.
   - So the clock is not yet stretched to hours in the battles. The next step is a sourced bout
     length or duty cycle, not a fitted one.
2. **Hastings flips toward the English (seed 3: English win; 8 runs: en 5 / nm 3, against en 3 / nm 5
   with the switch off).** Knob off, every 90 s lull ended with the stepped-back Norman foot charging
   the wall again: 93 impacts and 22 breaches of English bodies by 11:50. With per-pair standoff and
   a surge that closes without a new charge: 0 impacts, 0 English breaches, English losses p50 36% ->
   18%. Part of the old Norman win rested on that re-charge artefact. `engage_k 2` (standoff not
   quiet) gives the same split, so the quiet decision is not the cause.
3. **`rear_dissolves` (block_routs 42% -> 0%).** Under `flank_harm` a rear threat multiplies the
   harm the body takes (loss rate, push, shock) rather than draining at a flat rate. At standoff the
   front deals no harm, so the horse standing behind the block multiplies nothing. Off, flank is 43%
   of the drain. On, with every drain term 0, the block sits at morale 0.65 to the end of the 1 h
   test. This is the coupling the melee-tempo note warns about: a frontal clock slowed honestly
   exposes a rear-threat break that ran through frontal harm. du Picq's rear-first dissolution needs
   the threat to act on the rear ranks directly. Open, not patched.
4. **`melee_mult` 1.95 already averages the stand-off in** ("stand-off and flurries included",
   tuning.rs). With standoff modelled, the clash rate should be the hand-to-hand rate (higher), so
   with this switch on, casualties are counted low by the clash share. It is a double count to
   resolve when the duty cycle is sourced. Not moved.

Status: merged default off. The mechanism is in place for the melee-tempo work. Turning it on waits
on a sourced bout/lull duty cycle and a rear-threat drain that does not route through frontal harm.
