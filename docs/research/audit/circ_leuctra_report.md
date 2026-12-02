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

## 5. Phase-by-phase history match (dp_, 2026-12-02)

Base: origin/main efe031d. `battlesim eval scenarios/leuctra.json --runs 8` (seeds 1-8): historical fidelity
score 62.7, battle fidelity 69.1, winners Boeotian 4, Spartan 4. Each phase was traced in
`battlesim run --snap` for seeds 1-8, with contact minutes per command pair taken from the snapshots.

| Phase | History (source) | Sim (8 seeds) | Match? |
|---|---|---|---|
| P1 13:00-13:05 horse fight in front | The Spartan horse is "speedily worsted" and falls back on its own hoplites (Xen. 6.4.13 [V]) | One Spartan squadron breaks at 13:01, the other refuses and falls back. `k_cav_first` 100%, `spartan_cav_first` 100% | yes |
| P2 13:00-13:08 oblique advance, the Spartan extension | The column leads and the rest is held back (Plut. *Pel.* 23.1; Diod. 15.55.2). The Spartans open out their right (Plut. 23.1-2) | The column runs out about 375 m ahead of the refused wing. The outer mora extends at 13:05-13:08. `lc_d1_*` 0.85-0.91 | yes |
| P3 13:05-13:10 the column and the Band strike | Pelopidas strikes the Spartan right while it is still extending (Plut. 23.2). The column hits "that part of the army around the king" (Xen. 6.4.12-13) | Column contact 13:06-13:09 in every seed (grading 13:15 [D]). The Band hits the outer mora at 13:07-13:10 | yes (about 6 min early against a design time) |
| **P4 13:10-~13:40 the fight round the king** | At first the king's men win, then they are pushed back "under the pressure of the Theban mass" (Xen. 6.4.13-14). Cleombrotus falls | **First divergence.** The fronts lock and do not move. The Spartiates sit at cohesion 0 for 40+ min with morale above 0.8 and are not pushed back (`lc_d3_spartans` 37.5%). Column contact with the Lacedaemonian wing lasts 40-173 min (seed 2: 173 min against both the Spartiates and the inner mora). The Band (300, 12 deep) is ground down by the 800-man outer mora alone and routs at 13:25-14:49 in 7 of 8 seeds. **In all 8 seeds the eastern allied bodies wheel onto the column's west flank (first contact 13:17-13:35)**, and in 2 seeds the rallied Spartan horse engages the Band for more than 2 h. In seed 1 the inner mora ends up 14 m behind the Spartiates instead of on their left and backs them | no |
| P5 the left gives way, retreat over the trench | The allies give way when the right is pushed back. All cross the trench and ground arms in the camp (Xen. 6.4.14) | Follows P4: Spartan army breaks in 25%; `lc_d4_*` 0-12.5% | no (follows P4) |
| Losses | Lacedaemonians ~1,000 (Xen. 6.4.15), allies almost none (Paus. 9.13.11), Boeotians 47-300 | Boeotian p50 8.7%, Spartan p50 6.8%; Spartiate dead median 10.8% (sourced 57%) | no |

### Why P4 diverges (diagnostics, not adopted)

- **The allies are not the cause.** With the allied attack order removed (a diagnostic only, since the order is
  sourced), the result is still Boeotian 3, Spartan 5, and `spartan_right_routs` reaches only 25%. The column
  loses its frontal fight against 12-deep Lacedaemonians without the allies' help.
- **The depth weight is not the lever.** `support_push_k` 0 changes nothing, because the inner mora sits behind
  the Spartiates in only 1 seed. `support_push_k` 1 gives 59.5, and `depth_n0` 16 gives 57.6 (Boeotian 2 of 8).
  In the engine, the 50-deep column's 74 files do not out-kill or out-push the Spartiates. Melee lethality in
  seed 1 is 0.027 against the Boeotians and 0.002 against the Spartans per formed man-minute.
- **No missing sourced input was found.** The Band's place and depth are not given by Plutarch. *Pel.* 23 names
  only "his band of three hundred on the run", and *Pel.* 19 says only that Pelopidas kept the Band together
  "in the forefront of the greatest conflicts" (LacusCurtius, Perrin [V]). No source gives the allies' depth,
  the distance between the lines, or the ground beyond "a plain". Troop state (rest, wine, motivation) was
  already settled in sections 2-3.

### Owned elsewhere (dependencies)

- The column's push and the frontal fight between a 50-deep and a 12-deep phalanx belong to the Pydna/Leuctra
  mechanisms agent.
- The Spartiates holding at cohesion 0 with morale above 0.8 for 40 min belongs to the cohesion-collapse agent,
  as its mirror case.
- The eastern allies wheeling onto the column's flank is target selection under an attack-by-command order: the
  allies' target, the refused wing, is withdrawing, so the nearest enemy is the column. That is tactics, and the
  unwilling_k mechanism, already landed, does not stop a flank charge on a body engaged to its front.
- The inner mora stuck "Charging" behind the Spartiates (seed 1) is movement or tactics.

No change was made to `leuctra.json` in this pass.

## 6. P4 mechanisms: why depth does not give the column ground (dm_, 2026-12-02)

Test set: Leuctra, Marathon, Pydna (coordinator). Traces on origin/main b686ce8, seeds 1-8
(`BSIM_DEBUG_MELEE`, `BSIM_DEBUG_MTERMS`, `BSIM_DEBUG_GIVE`, and a temporary probe of `clear_step`'s blocker).

### Findings

1. **The depth law gives the 50-deep column only a 1.2-1.25x shove.** Fresh, the column pushes 430 against the
   Spartiates' 346-369 on the same 52 m (seed 1, seed 2): s = 0.08-0.11, so the loser gives about 1 m/min and
   loses a bout about every 10 min. depth_f = 1 + 0.5 ln(1 + r/4) is 2.30 at 50 ranks and 1.69 at 12 (x1.36),
   and the column's quality is lower (q 1.24 vs 1.35). With press_once_k the depth enters as (coh + depth_f - 1),
   so the ratio stays about 1.25.
2. **When the column does win the shove, the Spartiates cannot give the ground.** With mag 0.6-0.9 they are
   `cramped` (want 0.000, got 0.000 in `BSIM_DEBUG_GIVE`, seed 4, for most of 13:15-14:15). The step back is
   blocked in `clear_step` by friends abreast, not behind: the inner mora (1,190 of 1,252 blocked probes in seed 1;
   2,597 in seed 3, where it stands beside them, `Charging`, at a slight angle so their rear corners meet), the
   outer mora, and in seed 4 the allied block 7 (608 probes). `room_behind` then reads them as pinned by their own
   pressing ranks: any friend in Attack mode `Charging` whose box is within 1 m of the probe counts, wherever it
   stands. A pinned loser has no ground cost (`push_ground_room`), its packing (`press_k`) takes its men's arm
   room (`crowd` 0, so its blows and its shove fall to zero, seed 1 t 742-1102), and its cohesion falls through
   `push_coh_k`. Morale is untouched. **This is why a body at cohesion 0 (or packed to 1) holds for 40+ minutes
   with morale above 0.8**: nothing charges it for being driven while it cannot move.
3. **The column itself wears out instead.** Column morale falls slowly over 1.5-2 h from losses and the flank
   contacts (seed 4: 1.0 -> 0.41 by 15:00) and it routs at 14:00-15:32 in the Spartan-win seeds, after the Band
   has routed (13:40-14:00). Melee lethality favours the Spartiates (seed 1: 0.027 vs 0.002 per formed
   man-minute, circ section 5).
4. **Marathon is not a push case in the sim.** The 4-deep Athenian centre and the 15-deep Persian and Sakae
   hazarabam push almost evenly (87 vs 78-83 per pair, s 0.04-0.07, seed 1): the 0.6 + melee + 0.5 shield armour
   term (1.28 vs 0.88) and quality offset the depth (1.35 vs 1.78). The Greek centre wins by killing: blow power
   1.6 vs 0.1 per pair (hoplite melee 0.014, pen 0.55 against the sparabara's 0.008, pen 0.4 on hoplite armour).
   Herodotus 6.113's broken Greek centre needs the Persians to win the push (more weight for depth) or to kill
   hoplites, the melee owner's kill-ratio question.

### Tried

| Variant (8 seeds, local) | Leuctra | Marathon | Pydna |
|---|---|---|---|
| base | 66.3 (B 3, S 5) | 81.2 | 82.1 |
| depth_k 1.5, depth_n0 16 (push_depth_report) | 61.1 (B 1) | 79.8 | 85.6 |
| + support_push_k 1 | 59.6 (B 1) | 80.8 | 86.2 |
| pin_behind_k 1 (new) | 63.0 (B 2) | 80.8 | 81.7 |
| pin_behind_k 1 + depth 1.5/16 | 61.7 (B 1) | 80.3 | 87.1 |

**New switch `pin_behind_k`** (combat.rs `room_behind`; default 0, not adopted). A friend pins a losing body (no
step back, no ground cost) only when it stands behind it: centre more than half the body's depth behind its
centre, within its frontage, its front toward the enemy. The pin rule's own sources are about ranks pressing
from behind (Polybius 18.30.4; Hdt. 7.223; the French battles at Agincourt); a neighbour abreast is not that,
and a body driven against it is being pushed back (Xen. Hell. 6.4.14). In seed 3 the Spartiates are now driven
back (y 1597 -> 1605) and rout at 14:10. Pod A/B, 15 battles: 4 seeds -3.2, 8 -13.3, 16 -4.9, 24 seeds -1.1
(threshold 16): neutral, but Leuctra 66.1 -> 62.3 at 24 seeds. Not adopted while it lowers the battle it is for;
inv and the audit were not run for adoption.

### Open (owners)

- A physical depth law: no source gives the force a file transmits per rank. Ringelmann's rope-pulling losses
  (the citation in the depth-law comment) saturate near 8 men, which argues against a stronger law, not for one.
  The deep-column result at Delium, Nemea and Leuctra may come from staying power (fresh files replacing the
  front, the rear holding the front from flight; Krentz, van Wees) rather than shove; neither is modelled.
- A line driven back where its neighbour abreast blocks the step: physically the line bends at the junction. The
  engine blocks the step (clear_step) and converts the ground into packing and cohesion loss. The bend needs a
  movement change (movement owner).
- Spartiate killing at the collapse (400 of 700) and the hoplite-vs-light-foot kill ratio (Marathon): melee owner.
- The inner mora stuck `Charging` beside or behind the Spartiates (seeds 1, 3): tactics.
- Cohesion 0 with high morale: the co_ owner's low-loss collapse is the mirror case; finding 2 is the cause here.

### helpless_k (adopted, dm_)

A body packed by the press (`packed`, the share of its men with no room to strike: its blows and shove are x (1 -
packed)) takes the existing unanswered-harm rate m_unanswered on that share, counted once with the unanswered-fire
term (the larger), and as a blow (not soaked up by the leaders' recovery as a fear term is). Sources: du Picq,
Battle Studies (Gutenberg #7294, lines 7340-7343): the pike 'exposed him to injury without being able to return
blow for blow', felt as 'a passive role'; Napoleon via du Picq (7848-7855): 'the instinct of man is not to let
himself be killed without defending himself'. Seed 1: the packed Spartiates fall from 0.99 to 0.69 in 18 min
(before: 0.97). 8 seeds: Leuctra 67.2 -> 70.5 (B 4 -> 5), Marathon 80.0 -> 80.5, Pydna 89.1 -> 89.4, Agincourt
86.3 -> 86.5, Cannae 76.3 -> 73.9. Pod A/B 24 seeds: +0.5 (threshold 16): Leuctra +1.8, Cannae -2.3, Hastings +1.7,
Cynoscephalae -1.2. inv 0 on 15 battles x seeds 1-4. Audit (Leuctra and Cannae, seeds 1-4): face3 2.30 -> 1.76,
holes 0.99 -> 0.85, drift_idle 0.00 -> 0.001.

### bend_k (landed off, dm_)

A body losing the shove whose step back is blocked by a formed friend abreast (beside it, not behind) gives ground
along that friend's side: the part of the step that goes into the friend's flank is removed, so the line bends at the
junction (combat.rs `bend_step`, used for the shove and the bout step; it never steps onto any friend's ground). Only
a friend behind pins it (room_behind, as `pin_behind_k`). Sources: Plut. Aem. 20.4 and Livy 44.41.6-7 (parts of a
line pushed back while others press on); Polybius 18.30.4 and Hdt. 7.223 for the pin from behind.

8 seeds (7c2d258): Leuctra 67.2 -> 79.7 (Boeotian wins 4 -> 7), Pydna 89.1 -> 86.7, Cannae 76.3 -> 75.3, Agincourt
86.3 (1 French win), Marathon 80.0 -> 80.3. Pod A/B: -11.5 / -8.4 / -5.6 / -1.3 at 4 / 8 / 16 / 24 seeds (threshold
16), so neutral; Leuctra +3.5, Cynoscephalae -2.2, Hastings -1.4. **Not adopted**: inv shows 2 friend overlaps in
Zama seed 1 (Hastati W 2 / Numidians 10, onset `give_way`, t 4082). No bend step happens before t 4870 in that run,
so the overlap comes from a changed trajectory reaching a movement path (loose horse against formed foot), not from
the bend. It still blocks adoption until the movement owner has looked at it. The other 7 ancient battles show inv 0
at seeds 1-4.

### Staying power of the deep column (item 4, no new mechanism)

Its sourced parts are already engine switches: the rear band stepping into the gaps of the front (`band_step_s`,
du Picq line 1974: rear ranks 'at two paces distance for their turn'); relief by ranks (`band_relief_s`, du Picq
2923-2925, maniples 'self-renewing'); and the rear band's own fear (`band_fear_k`). line_relief.md 2 has hoplite
rear ranks replace the fallen, with no rotation, and du Picq argues the opposite of the rear holding the front
from flight: 'deep files were powerless to push the first ranks forward as they recoiled' (lines 1995-2003); 'the
contagion of flight spreads from the last ranks to the first' (2948-2950). No source gives a separate mechanism.
Bands on (`band_fear_k` 2, `band_step_s` 4, `band_relief_s` 240), 8 seeds on 9abcf47: Leuctra 73.7 -> 69.2,
Marathon 80.1 -> 80.7, Pydna 87.0 -> 85.2. Not pursued.

### press_wall_k and the bend_k blocker (dm_)

The Zama seed 1 overlap that kept `bend_k` off (Hastati W 2 / Numidians 10, `give_way`, t 4082) is a latent movement
path. The Numidian horse, a loose body 103 m wide, marched straight into Hastati W 2 and W 4 while they were locked in
melee (t 4074-4080): `clear_step` never stops a loose body at a friend, and phys.rs `transit` exempts it while it
marches. It then stopped on their ground to fight (Melee at 4082) with its pace for the tick spent, so `uncrowd` freed
it only at 4084. **`press_wall_k`** (movement.rs `clear_step_nb`): a loose body marching (not fleeing) may not pass
through the ranks of a formed friend locked in hand contact (melee or a bout's lull). Such a body's files are closed up
on the enemy and leave no lanes; a passage of lines goes through the intervals before the lines close or in a relief
(Polybius 15.9.9, 15.13.1; Livy 8.8.5-9). In the old state, Zama seed 1 friend_ovl 2 -> 0.

On its own `press_wall_k` exposes another latent overlap, in Pydna seed 1. Principes 6 takes a push+bout step back and
principes 5 a `give_way` step in the same tick, and the two together leave them at a gap of -0.5. That root was not
found (a tighter abreast-slide tolerance in `clear_step` did not remove it), so the two switches are gated together.
With `bend_k` 1 + `press_wall_k` 1: inv 0 on 15 battles x seeds 1-4 (60 of 60).

Adopted together (default 1 each): pod A/B 24 seeds -8.4 (threshold 16). Per battle: Cannae +1.4, Hydaspes +0.9,
Thermopylae +0.8, Leuctra -1.2, Zama -1.5, Cowpens -1.8, Cynoscephalae -2.9. The bend's Leuctra gain on the
older base (+3.5) is gone now that `helpless_k` breaks the packed Spartiates. Realism audit (Leuctra, Zama,
Cynoscephalae and Pydna, seeds 1-4): holes 1.47 -> 1.37, spread 20.7 -> 18.7, idle_off 0.96 -> 0.84, drift_idle 0,
face3 5.41 -> 5.61.

## 7. Phase pass on a3cbcfa (dh_, 2026-12-02)

Base: origin/main a3cbcfa (helpless_k, bend_k, press_wall_k, sweep_k, loose_gw_k adopted). 8 seeds: battle
fidelity 71.2, Boeotian 5 / Spartan 3. 16 seeds: 68.4, 8 / 8.

| Phase | History | Sim (8 seeds) | Match? |
|---|---|---|---|
| P1 horse fight | The Spartan horse is worsted first (Xen. 6.4.13) | `spartan_cav_first` 100%, `k_cav_first` 0.90 | yes |
| P2 oblique advance | Column leads, the weak wing is refused (Plut. *Pel.* 23.1; Diod. 15.55.2) | `lc_d1_*` 0.91-0.94 | yes |
| P3 column and Band strike | Column on the king, the Band on the extending right (Xen. 6.4.12-13; Plut. 23.2) | `column_contact` 1.00, `k_band_right` 0.75 | yes |
| **P4 fight round the king** | The king's men win at first, then are pushed back by the Theban mass; Cleombrotus, Deinon and Sphodrias fall (Xen. 6.4.13-14) | **First divergence.** The fronts stand still from 13:12 to 14:30 (seed 1: column y 1594, Spartiates y 1625). `lc_d3_spartans` 0.39. `cleombrotus_falls` 0%. Spartiate dead median 10% (sourced 57%) | no |
| P5 the left gives way | The left gives way and the army crosses the trench (Xen. 6.4.14) | `lc_d4_spartans` 0.18, `k_no_camp_fight` 0.27 | no (follows P4) |

**Trace of P4: who kills the column.** Melee casualties were summed per striker/target pair from
`BSIM_DEBUG_MTERMS` over the whole battle:

| Seed | Allies -> column | Spartiates -> column | Column -> Spartiates |
|---|---|---|---|
| 1 | 369 + 61 | 54 | 103 |
| 2 | 0 (allies never reach it) | 120 | 52 |
| 3 | 183 | 43 | 55 |

- Head on, the column and the Spartiates trade blows about evenly (seed 1, t 1000: 0.059 a tick on the
  Spartiates, 0.048 on the column). The Spartiates' own blows are cut to 0.65 because they are packed.
- In seeds 1 and 3 most of the column's losses come from the Peloponnesian allies on its west flank.
- The allies' order is sourced: Diod. 15.55.3 [V, LacusCurtius] has the Lacedaemonians attack "both wings with
  their phalanx in crescent formation". Its target is the refused wing, which withdraws as ordered (Diod.
  15.55.2). Foot under an attack order takes up the nearest enemy within its reach (`order_stick` 0), so the
  eastern allied bodies, marching on, wheel onto the column's flank.

**Tried: `unwilling_stick_k`** (tactics.rs; landed at 0). A body without the will to close
(`will_to_close` < 1 against a steady enemy) under an attack order on a named enemy takes up no other enemy
unless that enemy is upon it: in contact, or charging it. Sources: Hdt. 9.67; Xen. 6.4.15; Paus. 9.13.9.
- The allies then keep to the refused wing. But the inner mora and the Spartiates take over the column's flank
  and front: seed 1, Spartiates -> column 54 -> 271, inner mora -> column 0 -> 238.
- 16 seeds: 68.4 -> 67.0 (Boeotian 8 -> 6). 8 seeds: 71.2 -> 67.6. Not adopted.

**What this shows.** The allies are not the root. Whatever body comes onto it, the 50-deep column neither
gains ground nor out-kills the 12-deep Lacedaemonians, as section 6 found. Until the deep column's fight is
modelled (the depth law, its staying power, the Spartiate killing at the collapse), keeping the allies off its
flank only moves the killing to the moras. `cleombrotus_falls` at 0% belongs with the leader-hazard owner: the
king is with the Spartiates and `leads_from_front`, but their front takes few blows.

## 8. The depth law and Cleombrotus' hazard (dh_, 2026-12-02)

### What the engine gives depth today (combat.rs, morale.rs; main dbbbd2e)

| Channel | Where | Default |
|---|---|---|
| Shove | `melee_power` pressure: push_men x (coh + depth_f - 1), depth_f = 1 + 0.5 ln(1 + n/4): 4 ranks 1.35, 8 1.55, 12 1.69, 50 2.30 | on |
| A friend pressing behind adds its ranks | `support_push_k` | 0 |
| Staying power: rear band steps into the front's gaps; relief by ranks; rear band's own fear | `band_step_s`, `band_relief_s`, `band_fear_k` | off |
| Morale from losses | loss rate is a share of men0, so a deep body feels the same deaths less | on |
| Morale support from rear ranks as such | none | - |
| Packing | `press_k` `packed` takes arm room (blows x (1 - packed)); `helpless_k` morale drain on the packed share | on |

### Sources

| Claim | Source | Tag |
|---|---|---|
| The rear ranks "by the sheer pressure of their bodily weight in the charge add to its force", and "it is quite impossible for the first ranks to face about" | Polybius 18.30.4 (Paton, LacusCurtius) | [V] |
| The phalanx sixteen deep | Polybius 18.30.1 | [V] |
| Delium: the Thebans "by little and little forced them to give ground", "continually won ground and brake their ranks", the lines "striving to put by each others' bucklers" | Thuc. 4.96.3, 5, 7 (Hobbes, Perseus) | [V] |
| The Thebans 25 shields deep at Delium | Thuc. 4.93.4 | [S] (not on the fetched page) |
| Leuctra: not less than fifty shields; pushed back "under the pressure of the Theban mass" | Xen. Hell. 6.4.12, 6.4.14 (Brownson, Perseus) | [V] (section 1) |
| Plutarch *Pel.* 23 on the column | (section 1) | [V] |
| Matthew, *A Storm of Spears* ch. 10 (a compacted shove at the climax) | cited in combat.rs | [S] |
| Schwartz, *Reinstating the Hoplite*; Goldsworthy, "The Othismos" (War in History 1997); van Wees; Krentz | | searched, not found in a readable text this pass; their positions as summarised in combat.rs are [S] |
| Leaning force: three men leaning 792 N, pushing 609 N, combined 1,370 N; five men in a simulated panic 3,430 N; bent railings > 4,500 N; chest pressures of 3,600-4,000 N at the bottom of a pile; forces "due to pushing, and the domino effect of people leaning against each other" | Fruin 1993, *Engineering for Crowd Safety*, quoted by G. K. Still, *Causality* (gkstill.com) | [V] (as quoted) |
| 4,050 N for six broken ribs | Kroll et al. 2017 (compression_crush.md) | [S] |

### Derivation (`depth_phys_k`, combat.rs; landed at 0)

- **Each man adds his push.** He leans on the back of the man in front, and the pushes add down the file
  (Fruin's "domino effect"). That is about 1,370 / 3 = 457 N a man in the combined leaning-and-pushing posture.
- **The front man's chest caps it.** The file carries this only until the front man holds what a chest bears,
  about 4,000 N (Fruin; Kroll 4,050 N). Beyond that, a deeper file adds no force at the front: it only crushes
  its own front rank (`press_k`'s asphyxia).
- **Saturation:** n_sat = 4,000 / 457 = 8.8 ranks.
- **The law:** relative to the two fighting ranks' own push, depth_f = n/2 for n <= 8.8, and 4.4 beyond, taken
  through closed files only, as the old law was. No constant is fitted.

**What the physics says.** A literal shove cannot let a 50-deep column out-push a 12-deep phalanx: both are
saturated. The old logarithm gave 50 against 12 a ratio of 1.36; physics gives 1.0. Below saturation the
physical law is much steeper than the logarithm: 4 ranks 2.0, 8 ranks 4.0. So thin lines lose the shove to deep
ones much faster: Marathon's 4-deep centre against the 15-deep Persians, 2.0 against 4.4 (Hdt. 6.113: the
centre was broken). Depth beyond about 9 ranks must work through something other than the shove. The candidates:
- Staying power: the files are kept full.
- Polybius 18.30.4's second clause: the rear makes it impossible for the front to face about.
- Morale.
The engine has the band switches for the first and nothing for the second.

**Results.** Local, 8 seeds, off -> on:

| Battle | Off | On |
|---|---|---|
| Leuctra | 71.2 (B 5) | 70.7 (B 4) |
| Marathon | 85.2 | 84.5 |
| Pydna | 86.9 | 87.4 |
| Cynoscephalae | 76.6 | 76.5 |

Neutral. The full gate (pod A/B 24 seeds, inv on 15 x 1-4, audit) was not run: the pod's web terminal returned
404 at the handshake (2026-12-02 23:49 UTC). The switch is landed at 0, ready to be gated.

### Cleombrotus' hazard

Seed 1, `BSIM_DEBUG_LEADER`:
- The king stands with the Spartiates and leads from the front, so he takes their front band's loss rate, as
  Xenophon has him (6.4.13).
- The summed hit chance over the battle is 0.45, about one hit in three runs. It is the front band's losses
  (about 100 Spartiates in 80 minutes, against Xenophon's 400 of 700), times the officer ratio 1.4, times
  `chief_shield_k`'s household share, 0.23 while the body holds.
- A melee hit is a wound in 89% of cases (melee kill fraction 0.11, Ilerda). He only counts as killed on a
  second hit, so `cleombrotus_falls` (a `leader_killed` check) is about 0% in 8 seeds.
- His exposure does follow his place. He is rarely hit because the front of the Spartiates takes few blows,
  which is the same deep-column problem. A "carried off mortally wounded" (Xen. 6.4.13) is graded as a wound;
  that grading question is not changed here.

