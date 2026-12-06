# Pharsalus: battle circumstances as sourced inputs

Agent cp2_. Scenario `scenarios/pharsalus.json`. Question: after `breach_once_k` (86a506b) Pharsalus dropped by about 7
points. The repeated breach shock had been what finished Pompey's beaten horse and wing. Which circumstances of the
battle do the sources give that the scenario does not encode?

## 1. Where the battle is lost now

At the start (main 9e98861, 32 seeds) Caesar wins 16 of 32 and battle fidelity is 74.0. With `breach_once_k` 0, 8
seeds give 82.1 and 7 of 8 Caesarian wins.

Seed 2 traced, with `BSIM_DEBUG_MOR`, `_FIRE` and `_CHARGE`:

- **The frontal fight goes against the veterans.** By 07:30 Caesar has lost 1,252 men and Pompey 478. Pompeian
  pila kill 550 men of Caesar's centre first line, while Caesar's pila kill 254 in return. Pompey's cohorts have 409
  men to Caesar's 275. They stand in a line with its intervals closed: 900 files on the same 1.86 km where Caesar has
  518. The Caesarian cohorts' morale drains from losses (0.015-0.026/min, sens 0.74) and they rout at a median 21.5%
  loss, 20-40 minutes after contact. Plut. Pomp. 71.3 says "the battle was evenly contested at this point". The
  cohesion of Caesar's cohorts stays at 0.65 or above, so this is not the breach.
- **The six cohorts are broken by the horse.** They hold in only 19-25% of runs. Single unlucky rolls in the
  horse's break-before-contact test (p_break 0.013-0.029 against a cohort at morale 0.97) account for some of this.
  More often the cohorts' own lines are broken through in a long melee with the squadrons. That is the cohesion
  collapse in melee, which is the co_ agent's area.

## 2. Circumstances found

[V] means read this session: Caesar BC 3 on LacusCurtius (Loeb), Plutarch *Caesar* and *Pompey* (LacusCurtius),
Appian BC 2 (LacusCurtius), Frontinus *Strat.* 2 (LacusCurtius).

| # | Circumstance | Source | In the scenario? | Action |
|---|---|---|---|---|
| 1 | **Pompey's horse was raw and young**: "without experience in every kind of fighting, and did not expect or even know anything about such a kind as this"; "little conversant with wars or wounds, but young"; "fresh and inexperienced and still in the bloom of youth" | Plut. Pomp. 71.5, Caes. 45.3, Appian 2.76 [V] | No: experience 0.35, no note | **Encoded: 0.06** (derivation below) |
| 2 | The horse was confident, "seven thousand to Caesar's one thousand", and Labienus swore an oath | Plut. Caes. 42.3; BC 3.87 [V] | motivation 0.3 | Kept, now cited |
| 3 | 600 horse on Pompey's right by the Enipeus | Frontinus 2.3.22 [V] (Caesar 3.88 has "all" the horse on the left) | Yes, 600 Pontic horse, cited only to modern authors | Cited, no change |
| 4 | Pompey's order to stand and receive the charge "in close array" | BC 3.92; Plut. Caes. 44.7, Pomp. 69.4 [V] | Yes (hold from t=0) | — |
| 5 | Caesar's men halted midway "so that they might not approach the foe with their vigour exhausted", then after "a brief interval" ran in | BC 3.93.1 [V] | As the order delay (1-2 min) at the midpoint | Kept. The interval is not quantified; one to two minutes is the fast phase of recovery after a run |
| 6 | Most of Pompey's army was inexperienced, "tossing about in waves of tumult"; the allies grew restless | Plut. Pomp. 69.4; Appian 2.78 [V] | Yes (experience 0.35-0.75) | — |
| 7 | Pompey's strongest legions on the wings and centre, raw recruits in the spaces between | BC 3.88; Frontinus 2.3.22 [V] | Partly: one value per command (0.75 / 0.35 / 0.55) | Not changed. The commands mix strong legions and recruits in unknown shares |
| 8 | **Pompey's lines ten deep** | Frontinus 2.3.22 [V] | **No: 20 deep** (layout_note: 10 deep at 1.8 m a file needs 3.2 km; the frame has 1.9 km) | Open (section 4) |
| 9 | Caesar's army "in light order", ready to march; tents struck at dawn | BC 3.85; Plut. Pomp. 68.3 [V] | The legionary load (28 kg) is battle kit, without the sarcina | — |
| 10 | Heat; the fight lasted till noon | BC 3.95 [V] | temp 31 °C | — |
| 11 | Caesar's men had fought "want and hunger" before the battle | Plut. Pomp. 68.4 [V] | rest 0.75-0.8 against Pompey's 0.9 | — |
| 12 | The fourth line was hidden; it thrust pila at the riders' faces | Plut. Pomp. 69.3, 71.4; Appian 2.76 [V] | No (engine: no concealment for formed foot, no pilum thrust; conduct 7.1-7.2) | Not encodable as data. A pilum held as a spear (about 2 m) still does not outreach the horse (greek_cav reach 2.5), so `wall_walk_k`'s gate is unchanged |

### Derivation of item 1

On the scale in scenario.rs, raw recruits are 0, so the three narratives give 0. Caesar's own roster of the 7,000
(BC 3.4.3-6 [V]) names one body of soldiers by trade: the 500 Gabinians, Gauls and Germans left in garrison at
Alexandria. The rest are kings' contingents, Pompey's 800 slaves and herdsmen, and the young knights. Taking the
Gabinians at the value of Caesar's own Gallic and German horse (0.9) gives 500/7000 x 0.9 = **0.06**. The citation is
in the group's `note`.

## 3. Results

Battle fidelity (`battlesim eval`, aspect-weighted):

| | Seeds 0-15 | Seeds 16-31 | 32 seeds | Caesar wins | pom_cav_routed | Horse rout, median |
|---|---|---|---|---|---|---|
| Before | 72.5 | 75.5 | 74.0 | 16/32 | 78% | 09:09 / 07:51 |
| After | 71.2 | 73.4 | 72.3 | 14/32 | 84% | 07:42 / 07:48 |

- The change is noise: -1.7 at 32 seeds against a standard error of about 2.5. Under the not-WORSE rule it is adopted
  because it is sourced.
- The horse now breaks earlier and more often, as BC 3.93 says ("not a man of them stood").
- The winner does not change. The battle is decided in the frontal fight, where Caesar's first line routs within 40
  minutes in the runs he loses.
- Key checkpoints, seeds 0-15, before and after: cae_wins 44% -> 38%, pom_army_breaks 44% -> 38%, fourth_line_holds
  19% -> 25%, k_fourth_horse 12% -> 12%.
- `battlesim inv` seeds 1-4: 0 in every count.
- Data only; no other battle changes.

## 4. Still missing

1. **The frontal exchange, an engine issue.** At equal type quality (0.55, compensation_inventory.md), Pompey's denser
   front and bigger cohorts win the pila and melee exchange at about 2.6:1 in the first 25 minutes. Caesar's cohorts
   rout at about 21% loss. Plutarch has the fight "evenly contested" until the fourth and third lines decided it.
   - Masked mechanism: what made veterans hold a longer exchange. Experience feeds only morale sensitivity
     (sens = 1.3 - 0.6q - 0.25x), not the fight.
   - The cohesion collapse of the six cohorts in melee with the horse belongs to the co_ agent.
2. **Pompey's depth (item 8).** Frontinus' ten deep, with Plutarch's "close array", would put about 41 files of 0.9 m
   (Vegetius 3.14's 3 ft) on the cohort's present 37 m front.
   - That is a scenario-local close formation, and the engine would then fight twice the Pompeian files per metre.
   - Tried as `sword_order` (1.0 m) at 10 ranks: 8 seeds 74.5 (noise, Caesar 3/8). Not adopted: the formation's own
     note restricts it to non-Roman foot, and the file count then sets melee weight. The frame or the depth stays an
     open item, as the layout_note says.
3. ~~The routed horse rallies on the field and returns~~: fixed by a command refuge (section 5).
4. **The surprise of the hidden cohorts and the face thrust** (item 12): no engine mechanism.

## 5. The routed horse makes for the hills (command refuge)

**Why it came back.**
- The six cohorts do not pursue (`pursue: false`). A routed squadron is therefore 400 m clear of any enemy
  (`rally_clear_m`) within a few minutes.
- After `rally_min_s` (300 s) it rallies at rally_base 0.03/min x 2 (no incoming fire) x (0.5 + q) x officers.
- Seed 1 shows the result: squadrons broken at 07:18-07:24 rally at 07:32-07:56. Labienus' standing attack order then
  takes them back at Caesar's right.
- Between them, the rallied horse and Pompey's left break up the six cohorts. That is conduct note 7.8.

**The source.** The horse "not only quitted the position but forthwith in hurried flight made for the highest hills"
(BC 3.93.5 [V]); "they ingloriously took to flight" (Plut. Pomp. 71.5 [V]). The foot fled to the camp (3.95). This is
a circumstance of this body: where it fled.

**The change.**
- *Engine.* A `refuge` on a command (scenario.rs `CommandSpec::refuge`; world.rs `Command::refuge`) replaces the
  side's refuge for that command's fugitives. Read in movement.rs (where fugitives run) and morale.rs (no rally short of
  the refuge), with the side refuge's existing rules. It is plumbing for an input: with no command refuge the code
  path is the old one.
  - No scenario but Pharsalus sets one, so the other 14 battles cannot change.
  - Marathon (side refuge) at 4 seeds: 79.9 -> 79.9.
- *Data.* `pom_cav` gets the refuge off the map at (2830, -1500), along Pompey's retreat bearing (0, toward his camp on
  the hill, BC 3.85) from the horse's ground. The routed squadrons ride off the field.

**Results** (battle fidelity, Pharsalus):

| | Seeds 0-15 | Seeds 16-31 | 32 seeds | Caesar wins | pom_cav_routed | fourth_line_holds |
|---|---|---|---|---|---|---|
| Before (eecdf21) | 71.2 | 73.4 | 72.3 | 14/32 | 84% | 22% |
| After | 82.5 | 79.4 | **81.0** | **24/32** | **100%** | 38% |

- `battlesim inv` on Pharsalus, seeds 1-4: 0 in every count.
- Realism audit, Pharsalus seeds 1-4 (300 s snaps):

  | Metric | Before | After |
  |---|---|---|
  | face3 | 3.10 | 2.18 |
  | face3 rate | 8.4% | 6.7% |
  | holes | 5.44 | 3.78 |
  | drift | 0.70 | 0.64 |
  | idle_off | 0.84 | 0.14 |

- `driven_k` and this field are independent.

## 6. The hidden fourth line (`screen_k`) and the pilum thrust

**Source.**
- The six cohorts were told to keep "quiet and out of the enemy's sight" behind the Tenth and the horse (Plut. Pomp.
  69.3 [V]).
- They were "in ambush" (Appian BC 2.76 [V]).
- They routed the horse "by an unexpected onset" (Frontinus 2.3.22 [V]).
- The engine had no concealment for formed bodies: `conceal` is a skirmish-order property, and `los_perceive`
  (terrain) is off.

**Mechanism `screen_k`** (tactics.rs `perceive`; geom.rs `Obb::seg_span`; morale.rs). It is general, like the fog and
terrain tests already there.

- *Screening.* An enemy beyond the always-seen 60 m is not perceived when the sight line, from the watcher's eye to
  the heads of its men, passes through a body of its own side standing as high as the line there. Eye heights come
  from the unit types: foot 1.7 m, horse 2.5 m.
  - A rider sees over foot to foot.
  - Foot behind its own horse is hidden.
- *Surprise.* A body that comes to hand strokes with an enemy it first saw only inside 60 m has its morale drain
  multiplied by 1.75 for 150 s. That is the midpoint of "Surprise / unexpected fire: x1.5-2.0 for the first 2-3
  minutes" (docs/research/morale_cohesion.md 3; Keegan, Holmes).
- *Scope.* It applies anywhere a screen or fog hides an approach.

**Result.**

| Check | Result |
|---|---|
| Pharsalus, 32 seeds local (`screen_k` 0 -> 1) | 81.0 -> 81.1; Caesar 24 -> 26 of 32; fourth_line_holds 38 -> 50% |
| Pod A/B, 15 battles x 24 seeds | real-battle sum -0.9 against a threshold of 16: neutral. Largest moves: Zama +1.9, Waterloo -1.2, Austerlitz +1.1, Cynoscephalae -0.9; Pharsalus -0.2 |
| Invariants with `screen_k` 1 | Locally `battlesim inv` was 0 on Pharsalus, Austerlitz, Agincourt, Cannae, Cowpens and Cynoscephalae (seeds 1-4) and Gaugamela (seed 1). I stopped the rest of the local sweep, because the shared CPU lock made it take hours. The pod eval's physical checks (overlap, xcross, enemy_in, rout_thru, teleport) were 0 in all 24 seeds of all 15 battles |
| Realism audit, Pharsalus seeds 1-4 (0 -> 1) | face3 3.16 -> 2.89; holes 2.64 -> 1.66; blob 1.42 -> 0.07; drift 0.59 -> 0.59; face3 rate 10.1 -> 10.8%; idle_off 0.10 -> 0.40 (the same base measured 0.14-0.84 across runs today) |

**Adoption.** Adopted (default 1): it is sourced and general, neutral on the gate, and does not raise the invariants
or drift. Ablation: `BSIM_TUNE='{"screen_k":0}'`. It moves Pharsalus little: the cohorts already broke the horse at
first contact, and the surprise only adds to that.

**The pilum as a thrusting spear** (Plut. Caes. 45.2, Pomp. 69.3, 71.4; Appian 2.76): not encoded.
- A pilum held as a spear (about 2 m) does not outreach the horse's weapons (greek_cav reach 2.5). The reach rules
  (`reach_gap_m` 2.0, wall_walk's gate) therefore do not move.
- The refusals Plutarch describes ("they could not endure the upward thrust ... wheeling about") already emerge:
  `charge_refused` and `broke_before_contact` of the squadrons at the cohorts, in every seed.
- The part about the riders fearing for their faces is a morale input of the riders. Pompey's horse's raw
  experience now carries it (section 3).

## 7. Experience and fighting power (the frontal fight)

Section 4 said experience feeds only morale sensitivity. **That was wrong.** Melee power already reads it:
q = (0.5 + 0.7 quality + 0.2 experience) x leadership (combat.rs `melee_power`), and so does aim (0.7 q + 0.3 x).

- At Pharsalus this gives Caesar's veterans (experience 0.9-0.95) about 11% more blow than Pompey's centre (0.35).
- No source read gives a larger, quantified effect of experience on killing power, so I propose no change.
  - Vegetius 1.1 and BC 3.93's "profiting by the experience they had gained in former battles" are qualitative.
  - Sabin JRS 2000 and Goldsworthy 1996 were not read.
- What decides the frontal exchange in the sim is numbers on the front: 900 Pompeian files to 518. Pompey's 20-deep
  bodies with closed intervals are a frame choice (section 4, item 2).
- Since the horse refuge (section 5), Caesar wins 24-26 of 32, and the frontal fight now holds until the fourth line
  and the third line decide it.

## Collapse drop (mpa_, 2026-12-06)

collapse_file_k 1 + obj_taken_k 2 gate (lull_run/cgot, 15 x 24): Pharsalus 84.4 -> 81.2. Points lost: pom_army_breaks
+0.75, cae_wins +0.50, pom_killed +0.28, pom_left_routs +0.26; Caesarian loss p50 0.19 -> 0.30.

First divergence, collapse_file_k 0 vs 1 on a3230a8, seeds 1-4 (scratch /tmp/claude-0/dpm/mpa/ph): the frontal
fight, 07:36-07:38 in every seed. A Caesarian **first-line** cohort routing in hand contact loses more men at the
break (s1 Centre 1st line 16: 219 -> 202; s2 VII/X 1st line 8: 190 -> 177; s3: 175 -> 156). In both arms 8-12 of
Caesar's 32 first-line cohorts rout before 08:30 (losses at rout p50 25.5%), with the horse and 1-3 fourth-line
cohorts. Caesar BC 3.93.1-3 and 3.94.1 [V]: the first line sustained the fight and the third line came up to relieve
the tired men; no Caesarian foot line broke. So collapse_file_k bills correctly for a rout that should not happen:
the fault is section 1's frontal fight (the cohorts' loss drain at 0.015-0.026/min against the 10-deep Pompeian line)
and the relief by the second and third lines, not the switch. Not changed here.

## Why Caesar's first line routs unrelieved (phr_, 2026-12-06)

History: no Caesarian foot line broke. The first line sustained the fight (BC 3.93.1-3 [V]), and Caesar's third
line, "undisturbed and up to that time had retained its position", came up "fresh and vigorous in place of the
exhausted troops" (BC 3.94.1 [V], LacusCurtius). Caesar does not describe a relief by the second line at
Pharsalus (line_relief.md 1.2). In the sim, 8-12 of the 32 first-line cohorts rout before 08:30.

Traces: frozen d131853 (Pharsalus is identical on main bee5a69); dev builds on bee5a69. Seeds are the eval's
seeds 1-8. Scratch is in /tmp/claude-0/dpm/phr/ph.

**1. The relief never reaches the first line.**
- Seed 1, `BSIM_DEBUG_RELIEF='Centre 1st line'`, 07:07-08:36: 650 relief checks. 626 end "no reliever behind" and
  21 "no free interval beside F". The run has 0 relief events.
- Each of Caesar's lines is its own command (cae_c1, cae_c2, cae_c3). Under `relief_line_k` 1, `relieve_lines`
  looks for relievers only in F's own command, which is one row with nobody behind it.
- The second line's scripted attack fires only at 20% of the first line routed. That order is not a relief.
- The third line's ordered relief (07:40-07:44) goes through `relief_iv_k`. That needs a free interval beside F
  of at least the reliever's front plus 1.5 m (1 m offset, 0.5 m clearance). The cohorts are deployed with
  intervals equal to their front (29.1 m at a 58.2 m pitch, the Polybian order in the layout_note), so the
  nominal interval is always short.
- The trigger is not the blocker. While the cohort is Steady, its push share s_F stays at 0.50-0.52, so it does
  not ask for relief. Once it is Shaken, s_F is 0.44-0.46, and it asks for relief for up to 18 minutes before it
  routs (Centre 1st line 1, 08:15-08:33).

**2. What breaks them is the loss drain of an unrelieved frontal fight.**
- `BSIM_DEBUG_MOR`, Centre 1st line 16 (routs 07:36): morale falls from 0.86 to 0.35 between 07:14 and 07:34.
  - The loss term is 0.012-0.018/min against recovery of 0.005-0.009.
  - Front-band fatigue is 0.86 from 07:14.
  - The flank term (0.015) and the unanswered term (0.022) appear only in the last four minutes.
- Cohort 13 (routs 08:15) shows the same pattern over 70 minutes in contact, with the loss term at
  0.006-0.011/min.

**3. Counterfactuals.** Seeds 1-8. "Routs" counts Caesar's first-line cohorts that rout before 08:30.

| arm | fidelity | Caesar wins | routs | note |
|---|---|---|---|---|
| base | 86.1 | 8/8 | 56 (4/7/5/6/12/15/4/3) | |
| `relief_line_k` 2 (sibling lines relieve) | 82.6 | 7/8 | | s1: 6 reliefs (Caesar 5, from 07:13; Pompey 1); 121 "no free interval" for the second line |
| `relief_line_k` 2 + `relief_cover_k` 1 | 79.5 | 6/8 | 53 | Caesarian dead 1,215 -> 1,524; pom_army_breaks 1.51 pts |
| `sup_quincunx_k` 1 | 85.5 | 8/8 | 56 | |

- **`relief_cover_k`** fixes a fault in sibling relief. `covering_friend` (tactics.rs) searches only the relieved
  body's own command, so a first-line cohort relieved by the second line is covered by nobody. Its attack order
  sends it straight back in: with `relief_line_k` 2, seed 1, VII/X 1st line 1 is relieved at 07:13 and is back in
  melee by 07:22. Under the switch, its parent's sibling lines cover it too: "hastati sequebantur", Livy 8.8.10.
- **`sup_quincunx_k`** fixes a fault in the morale support test. Under `support_lateral` it needs the friend behind
  within half the sum of the two fronts. Caesar's second line stands behind the first line's intervals at exactly
  that offset (29.1 = 0.5 x (29.1 + 29.1)), so it never counts as a support. `covering_friend` already counts the
  same pair as covered (offset < 0.5 w_R + w_F, Polybius 15.9.7). Under the switch, the support test uses that rule.

**Result.**
- Neither the relief's reach nor the line support changes the number of first-line routs (56 / 53 / 56).
- Sibling relief lowers the pressure Caesar's army puts on Pompey's line, and Pompey's army then fails to break in
  1-2 of 8 seeds.
- The routs come from the frontal exchange itself: 900 Pompeian files to 518, and pila 550 to 254 (section 1 and
  section 4 item 1).
- Both switches are parked, not landed (/tmp/claude-0/dpm/phr/relief_cover_sup_quincunx_parked.patch). They are
  correct as rules, but they do not move this battle.
- Open, for the frontal-exchange and casualty owners: the casualty rate of the first-line fight (Caesar's dead
  p50 1,215 against BC 3.99's 200 soldiers and 30 centurions), and Pompey's depth and closed intervals (section 4
  item 2).
