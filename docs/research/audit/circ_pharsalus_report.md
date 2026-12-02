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
