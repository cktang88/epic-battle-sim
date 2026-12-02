# Leuctra (371 BC): battle circumstances as sourced inputs

Scope: `scenarios/leuctra.json` only (data change; no engine change, no new script trigger). Method: the shared
circumstances brief (sourced inputs only; the outcome must emerge).

## 1. Sources read for this pass

Tags: **[V]** read in this pass; **[S]** taken from the secondary literature or the conduct doc without re-reading.

- Xenophon, *Hellenica* 6.4.7-15 (Brownson, Perseus): each section read [V].
- Plutarch, *Pelopidas* 23 (Perrin, LacusCurtius) [V].
- Diodorus 15.55-56 (Oldfather, LacusCurtius) [V].
- Pausanias 9.13.8-12 (Jones, Perseus) [V].

## 2. Circumstances found and how each is encoded

| # | Circumstance | Source | In the scenario before | Change |
|---|---|---|---|---|
| 1 | Omens and Theban morale: the virgins' tomb is decorated, temples open of themselves, the arms vanish from the Heracleium; the Thebans are "somewhat encouraged" (some said it was all devised by the leaders) | Xen. 6.4.7 [V]; Paus. 9.13.9 [V]: "the Thebans realized that what was at stake was their country, their wives and their children" | Boeotian army `motivation` 0.8, Band 0.95 | None: already encoded |
| 2 | Spartan horse "exceedingly poor". The rich kept the horses; the appointed trooper got "his horse and such arms as were given him" only when the ban was called, and took "the field on the moment's notice". The riders were "least strong of body and least ambitious". The Theban horse was "in good training" from the Orchomenian and Thespian wars | Xen. 6.4.10-11 [V] | Spartan horse quality and discipline 0.4, `motivation` -0.2, `experience` 0.2 (command); Boeotian horse experience 0.75 | **Spartan horse `experience` 0.2 → 0.0** (`sourced` block). Riders given horse and arms on the day are raw recruits in the schema's sense (`UnitGroupSpec.experience`: raw recruits 0) |
| 3 | The Theban column was picked men, a match for the Lacedaemonians: Epaminondas "selected from the entire army the bravest men and stationed them on one wing"; "the Lacedaemonians themselves and the Thebans were not badly matched adversaries"; "at first both fought ardently and the battle was evenly poised" | Diod. 15.55.2 and 15.55.4 [V]; Paus. 9.13.9 [V] | `theban_hoplite` type quality 0.75, a design value for the average Theban hoplite | **Column `quality` 0.75 → 0.852** (`sourced` block), the man-weighted quality of the Lacedaemonian wing it met: (700 × 0.97 + 1,600 × 0.80) / 2,300 = 0.852. These are the Spartiate and perioikoi type values; the strengths are from Xen. 6.4.15 [V] and conduct 2.2. Quality only: discipline, drill, depth and experience are unchanged |
| 4 | Unwilling allies: "one and all without heart for fighting, while some of them were not even displeased"; "hitherto not the best of friends, now showed most clearly their hostility, by their reluctance to stand their ground, and by giving way wherever the enemy attacked them" | Xen. 6.4.15 [V]; Paus. 9.13.9 [V] | `motivation` -0.3 (command, undifferentiated) | **Allies `motivation` -0.3 → -0.5** (`sourced` block). Derivation by precedent: the repo's only other body made to fight for a cause it did not hold is the Thebans held as hostages at Thermopylae (Hdt. 7.222; `thermopylae.json` `thebans`), at -0.5 |
| 5 | Depths: the Spartans "not more than twelve" deep (each half-company led three files abreast); the Thebans "not less than fifty shields" | Xen. 6.4.12 [V] | ranks 12 and 50 | None: already encoded |
| 6 | Wine at the midday meal: Cleombrotus held his last council after the morning meal, "and drinking a little, as they did, at the middle of the day, it was said that the wine helped somewhat to excite them" | Xen. 6.4.8 [V] | (council and timing: start 13:00) | **Not encoded as a unit state.** Xenophon ties the wine to the council's decision to fight. The decision is the scripted order (Cleombrotus leads the army forward, 6.4.13). He says "a little", "as they did" (it was customary) and "it was said". No source says the men fought worse, so a cut to discipline or quality would have no source |
| 7 | Spartan right "moving confusedly" while extending when the Band struck | Plut. *Pel.* 23.2-3 [V] | scripted extension (Plut. 23.1-2) and Band charge | None: the disorder is meant to come from the manoeuvre itself |
| 8 | The beaten Spartan horse "fell foul of their own hoplites" | Xen. 6.4.13 [V] | the engine's fugitives barging through friends | None (engine) |
| 9 | Camp followers and those unwilling to fight were driven back into the Boeotian camp, "much larger and more densely massed than it had been before" | Xen. 6.4.9 [V] | not modelled | None: the men were non-combatants and the passage gives no fighting strength |
| 10 | Thespians and disaffected Boeotians sent home before the battle | Paus. 9.13.8 [V] | refused wing 2,500 men, `motivation` 0.4 | None: already encoded |
| 11 | Heat: early July, midday | Plut. *Ages.* 28.5 and Xen. 6.4.8 for the hour [S] | `temp_c` 32, the same for both sides | None |

## 3. Results

The values are taken from the sources, not tuned. All runs use the current engine defaults.

| | before | after |
|---|---|---|
| 8 seeds (1-8): battle fidelity, wins B:S | 60.1, 0:8 | 66.6, 3:5 |
| 16 seeds (1-16, the decision run) | 62.7, 5:11 | 66.4, 7:9 |
| 48 seeds (1-48) | 63.1, 13:35 | 66.7, 19:29 |
| aspects at 48 seeds: objective / contact / disposition / leaders / losses / event | 60.2 / 67.7 / 56.5 / 53.1 / 47.3 / 72.0 | 66.4 / 72.3 / 58.6 / 59.1 / 47.7 / 77.5 |
| `cleombrotus_falls` (A) passes | 4% | 12% |
| `spartan_right_routs` (A) passes | 19% | 29% |
| `boeotian_army_holds` (A) passes | 44% | 52% |
| `k_refused_wing` (A) passes | 25% | 40% |
| `allies_light` (B) passes | 81% | 67% |
| `spartiates_dead` (B) median | 2.0% | 4.0% (sourced ~57%) |
| `battlesim inv`, seeds 1-4 | 0 | 0 on every count |

On their own, at 48 seeds (16 + 16 + 16): column quality 63.1 → 66.3, Spartan horse experience → 65.7, allies'
motivation → 63.0 (neutral). Each is within noise or better, and none is WORSE.

Note on the old README line "Spartans win 8/8": at 16 and 48 seeds the old scenario already gave the Boeotians
about one seed in four, and seeds 1-8 happened to give none.

## 4. What is still missing (not circumstances; engine)

- **The Spartan horse still beats a Boeotian squadron in about half the seeds** (8/16 after, 7/16 before; the
  `BSIM_DEBUG_CAVDEC` trace). `cav_decide` turns the side with the lower contact pressure. A Boeotian squadron
  that meets the Spartan horse with part of its front only, for example after its partner squadron has ridden off
  in pursuit, falls to about a third of its fresh pressure (seed 1: P 90 against 168; P ~270 fresh). That is
  contact geometry, not troop quality. Experience barely enters (it is 0.2 of the `q` factor in `melee_power`
  only), so Xenophon's "exceedingly poor" horse can still win the horse fight. That needs a horse-fight mechanism
  in which quality and discipline weigh. It is outside a data change.
- **The column wheels.** In seed 1 the column runs in, meets the Spartan horse and the outer mora on its left
  front, turns to face about 110° (east-south-east), and the Spartiates come onto its right. Facing and change of
  front are another agent's area (tactics.rs facing).
- **Cleombrotus rarely falls** (12%). This is leader risk, not a circumstance.
- **A Spartan break kills too many.** When the Spartan army breaks, its losses run to 70-90% (p90 84%), and the
  allies are cut down in the pursuit against "not a man of them had fallen" (Paus. 9.13.12). The Spartan dead
  (Xen. 6.4.15: ~1,000, 400 of 700 Spartiates) do not come from the frontal fight: Spartiate dead have a median
  of 4%. This is the pursuit and casualty agent's area.
- **The unwilling allies still advance 600 m and engage the refused wing** in 60% of seeds. Motivation enters only
  the starting morale, the rout threshold and recovery. Nothing in the engine makes reluctant troops hang back or
  give ground before contact (Paus. 9.13.9 "giving way wherever the enemy attacked them"). A general mechanism for
  that (motivation < 0 lowering the will to close) would be the sourced engine route. It was not attempted here
  because a separate agent is working on Leuctra mechanisms.
