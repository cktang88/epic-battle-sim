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


## 9. Deep phase pass on 97dd4d8 (lx_, 2026-12-04)

Method: the Waterloo one. Write the sourced timeline, trace seeds 1-8 (`battlesim run --snap`, every 30 s), set
each phase next to history, and find the first term that diverges. Base: origin/main 97dd4d8, fastrel binary.
8 seeds: battle fidelity 68.9, Boeotian 4 / Spartan 4. 24 seeds: 68.8, 12 / 12.

### 9.1 Sourced timeline

No source gives a clock time except "after the morning meal ... at the middle of the day" (Xen. 6.4.8). The 13:00
start and the minutes below are [D].

| Phase | History | Source |
|---|---|---|
| P0 before | Council after the morning meal, a little wine at midday. Hieron's mercenaries and the Phocian and Heracleot horse drive the departing Boeotian camp followers back into the camp | Xen. 6.4.8-9 [V] |
| P1 T+0-3 | Both sides post their horse in front of the phalanx. The Lacedaemonian horse is "speedily worsted"; "in their flight they had fallen foul of their own hoplites" | Xen. 6.4.10-11, 6.4.13 [V] |
| P2 T+0-6 | Epaminondas draws his phalanx obliquely to the left; the weak wing is told to avoid battle and give ground. Cleombrotus "began to lead his army against the enemy". The Spartans start to open out their right to envelop the column | Plut. *Pel.* 23.1 [V]; Diod. 15.55.2 [V]; Xen. 6.4.13 [V]; Plut. 23.1-2 [V] |
| P3 T+5-10 | Pelopidas with the 300 "on the run" strikes "before Cleombrotus had either extended his wing or brought it back"; the Spartans "moving confusedly about among each other". "The companies of the Thebans were now charging upon them" | Plut. 23.2-3 [V]; Xen. 6.4.13 [V] |
| P4 T+10-~40 | The fight round the king: "at first" his men have the better of it (they carried him off alive); "evenly poised"; Cleombrotus wounded, a "great mound of corpses" round him; Deinon, Sphodrias and Cleonymus fall; the royal guard and the rest "fell back under the pressure of the Theban mass"; "as they gave ground they would not break their formation", then "utter rout" | Xen. 6.4.13-14 [V]; Diod. 15.55.4-5, 15.56.2 [V] |
| P5 | The left, seeing the right pushed back, gives way; all cross the trench and ground arms at their camp. "Epameinondas' corps pursued the fugitives" | Xen. 6.4.14 [V]; Diod. 15.56.3 [V] |
| P6 | "Almost a thousand" Lacedaemonians, about 400 of some 700 Spartiates; allies few or none; Boeotians 47-300 | Xen. 6.4.15 [V]; Paus. 9.13.11-12 [V]; Diod. 15.56.4 [V] |

Moderns (Buckler, Hanson *Cl. Ant.* 7, Tritle, Devine): not read in this pass. Their positions on the Band and the
oblique are in conduct/leuctra.md section 1 as [SEC].

### 9.2 Phase by phase, seeds 1-8 (base)

| Seed | Winner | Boeotian horse broken by Spartan foot | Band cohesion at contact | Spartiates' cohesion at contact | Spartiates rout | Column routs | King hit | Spartiates lost | Wing lost |
|---|---|---|---|---|---|---|---|---|---|
| 1 | B | 2 squadrons | 0.00 | 0.66 | 14:23 | - | - | 14% | 11% |
| 2 | S | - | 0.96 | 0.29 | 13:07 | 14:12 | - | 14% | 13% |
| 3 | S | 1 | 0.98 | 0.96 | 13:46 | - | - | 16% | 18% |
| 4 | B | 1 | 0.00 | 0.84 | 13:47 | - | 15:22 | 23% | 16% |
| 5 | B | - | 0.96 | 0.00 | 13:48 | - | - | 63% | 56% |
| 6 | S | - | 0.96 | 0.96 | - | 14:16 | - | 3% | 5% |
| 7 | B | - | 0.97 | 0.98 | 13:44 | - | 15:02 | 44% | 52% |
| 8 | S | - | 0.97 | 0.96 | 14:40 | - | - | 15% | 13% |

- **P1, half matched.** The Lacedaemonian horse breaks first in 8/8 and runs back through its own foot: the inner
  mora's cohesion is 0.21-0.52 at contact in 7/8, the Spartiates' 0.29 and 0.00 in seeds 2 and 5 (router passage,
  movement.rs `separate`). That is Xen. 6.4.13. But the victorious Boeotian horse follows the beaten horse up to the
  Spartan line, is charged by the Spartiates and breaks in 3/8 (seeds 1, 3, 4). In seeds 1 and 4 it then flees
  north through its own Sacred Band: the Band's cohesion falls from 1.00 to 0.00 at 13:04-13:05 (seed 1,
  (1657,1497)), before Pelopidas' charge, and it routs at 13:23 and 13:50. No source has the Boeotian horse
  beaten; this is the mirror of Xenophon's sentence. Not yet fixed (9.4).
- **P2, P3 match** (column_contact 1.00, k_band_right 0.65 at 24 seeds).
- **P4 is not "the Spartiates are never pushed back".** On this base they rout in 7/8 (13:07-14:40). What diverges
  is what follows: the Spartan army breaks in 0/8 (spartan_army_breaks 0% at 8 seeds); a routed Spartiate body
  rallies within 10-20 minutes and comes back (seed 2: rout 13:07, morale 0.25 -> 1.00 by 13:26, into the
  column's rear at 13:30, the column routs at 14:12); and the killing is low: Spartan melee casualties are
  270-375 men a run on the whole side (`casualties by cause`), Spartiates 3-23% except where they were caught
  (seeds 5 and 7).
- **P5, P6.** The column and the Band never pursued (below). When the Spartan army does break later (seed 4 at
  15:28) the army pursuit cuts down 78% of the side, allies included (pursuit 7,665 men), against Paus. 9.13.11.

### 9.3 Root cause 1: the column and the Band were forbidden to pursue (landed, data)

**Claim.** The orders of the Theban column (13:00, 13:04 run) and the Sacred Band (13:00, 13:05 run) carried
`"pursue": false`. No source was given for it; the conduct doc (section 4, P5) has "Epameinondas' corps pursued
the fugitives" (Diod. 15.56.3, re-read on LacusCurtius [V]: "Epameinondas' corps pursued the fugitives ... slew
many who opposed them") and no storming of the camp (Xen. 6.4.14). When the scenario was written, `pursue: false`
read as no word. Since no_pursue_k (88d704b) an explicit false binds as the 'never' doctrine (tactics.rs
`told_not_to_pursue`), so from then on the Thebans could follow a beaten Spartiate body only by disobedience.

**Fix.** The word is removed from those four orders, so the side's sourced `limited` doctrine applies: a follow-up
of the beaten enemy to the engine's 500 m (tactics.rs `pursuit_limit`), which from the contact line (y ~1650) ends
short of the trench (y 2230). The Spartan side's `pursue: false` (Spartan practice of short pursuit) and the
Boeotian horse's (its re-forming order after the horse fight is [D]) are left.

**Evidence and counterfactual** (same binary; the base is the file before the change):

| | base | pursue removed |
|---|---|---|
| 24 seeds battle fidelity | 68.8 | 69.6 |
| winners B:S at 24 | 12:12 | 14:10 |
| boeotian_army_holds (A) | 70.8% | 79.2% |
| ratio (B) | 8.3% (median 1.6) | 25.0% (median 3.8) |
| lacedaemonian_wing_dead median | 0.096 | 0.069 |
| spartiates_dead median | 0.085 | 0.056 |
| 8 seeds (1-8) | 68.9, 4:4 | 71.0, 6:2 |
| inv seeds 1-4 | 0 | 0 |

Seeds 2 and 8 change winner. Seed 2 (trace): the Spartiates still break before the column at 13:07; the column
and the Band now follow (`Pursui` 13:08-13:12) and the fight moves south; the rallied Spartiates meet the Band
near the trench (y ~2200, 13:56) instead of the column's rear (base: rear contact from 13:30, column routs 14:12),
and the column does not rout. The
losses checks fall: the pursuit breaks contact with bodies that would otherwise have been ground down in place, and
Spartan losses are still mostly melee (9.2). Audit, seeds 1-8 (mean, sd over seeds): face3 0.76 (0.31) -> 0.93
(0.41), face3_pct 20.1 (5.9) -> 22.5 (8.5), spread 11.5 (8.8) -> 10.9 (7.5), idle_off 0.07 -> 0.07, drift_idle 0
-> 0: every change within one seed-to-seed sd.

### 9.4 Still open after this landing

- P1: the Boeotian horse pursuing onto the Spartan foot and breaking through its own Band (3/8 and 2/8).
- P4/P5: no army-level break once the king's wing is beaten; the routed Spartiates rally and return; low killing
  in the fight round the king; Cleombrotus hit in 2/8 and only after 15:00.

## 10. The army-break judgement and the Boeotian horse (lx_, 2026-12-04, on edec7e2)

Base edec7e2 (fastrel). Local gate, pod down: 15 battles x 24 seeds (lx_tools/lab.sh, chunks of 4 seeds), inv on
15 x seeds 1-4, realism audit on Leuctra seeds 1-8 (mean, sd over seeds). Threshold on the summed delta at 24 seeds
+-16. No reviewer agent was available in this session: each claim below is written to be refuted, with its trace,
seeds, numbers and counterfactual, and the checks I ran against it are listed under it.

### 10.1 Root cause 2: the allies withdrawing by order were the army's "intact reserve" (landed, engine)

**Claim.** The Spartan army does not break after the king's wing is beaten because army_rule's threshold
theta x resolve x (1 + reserve / committed) counts the seven allied bodies as an intact reserve even after their
sourced order to give way (Xen. 6.4.14, the `withdraw` at the Spartan right's 20% routed). Trace
(BSIM_DEBUG_ARMY=cmd, seed 2): the Spartiates rout at 13:06 and the allies get the withdraw at 13:07; from 14:20
the lost-or-fleeing share of the committed line is 0.62 against a threshold of 0.64-0.69, which is 0.448 x (1 + 0.54):
the 0.54 is the allies, standing at the camp under the withdraw order (mode Hold once arrived), counted as reserve.
The army never breaks in that run.

**Fix.** `reserve_order_k`: a body whose command is under an order to withdraw (falling back, or halted where it
was sent) is not in the reserve. The parked `reserve_will_k` (a reserve body counts by its will to fight,
1 + min(motivation, 0); Xen. 6.4.15 "one and all without heart for fighting") lands with it. `army_rout_k`: the
committed line's count takes a routing body's men whole, as the rule's own definition ("lost or fleeing") and
army_rule 2 do; the 0.5 had no source.

**Counterfactuals** (same binary, switch off):

| Leuctra, seeds 1-8 | base | will only | order only | rout only | all three |
|---|---|---|---|---|---|
| battle fidelity | 71.0 | 71.0 | (see 24) | 71.0 | 71.8 |
| Spartan army breaks (runs) | 4 | 4, same times | 6 | 4, times -0 to -3 min | 7 (with 10.2) |

The first version of reserve_order_k required the body to be moving back (mode Withdraw) and changed only seed 3:
once the allies reach the camp their mode is Hold and they counted again. That is why the rule keys on the order.
`reserve_will_k` alone changes no Leuctra run: before the right is beaten the break is far off whatever the
reserve, and after it the allies are under the withdraw order. It is kept because it is the sourced statement of
the same judgement for unwilling bodies not under such an order (Agincourt's -0.1 levies: +0.1).

**24 seeds, 15 battles:**

| | summed delta | Leuctra | Agincourt | Cynoscephalae | others |
|---|---|---|---|---|---|
| will + order vs base | +1.1 | 69.6 -> 70.6 | +0.1 | 0 | 13 battles bit-identical |
| rout added (all three vs will + order) | -4.7 | -0.3 | -1.9 | -1.1 | each within +-0.5 |
| all three vs base | -3.6 | +0.75 | -1.8 | -1.1 | |

Re-checked after rebasing onto dffeaa5 (march_hold_k, cav_about_k landed meanwhile), 4 seeds, the three switches
off vs on: -1.3 summed (thr 40), Leuctra 71.9 -> 73.4, Agincourt -1.5; Leuctra seeds 1-8 on: 73.7 (B 7 / S 1).

Leuctra checkpoints, 24 seeds (pass rate): spartan_army_breaks 21% -> 33% (will + order) -> 38% (all three);
boeotian_win 58% -> 67% -> 62%; k_no_camp_fight 25% -> 29% -> 38%; spartan_allies_dead 62% -> 54% -> 58%.
army_rout_k's cost is Agincourt's dispositions at 11:45-12:30 and k_main_press (the French break 1-15 minutes
earlier, so the main and rear battles are graded after they have gone) and one English break (seed 12) in a run
where the English line already reached 0.6 lost-or-fleeing; reported as a masked mechanism (the English breaking
at all is the old Agincourt divergence, not this rule).

**Checks against the claim.** (1) The reserve really was the allies: with reserve_order_k the seed-2 threshold
drops to 0.45 and the army breaks at 14:54. (2) The break never comes before the allies' withdraw: final set, seeds 1-8,
withdraw -> break 13:07 -> 14:54, 13:40 -> 15:55, 14:07 -> 15:05, 13:37 -> 14:25, 13:09 -> 13:13, 13:48 -> 13:51,
13:40 -> 14:43, and seed 1 (13:44) no break (base: 4 breaks, 44-98 minutes after the withdraw). Seeds 6 and 7
break within 4 minutes: there the committed wing was already past the threshold and only the allies held it up. (3) Inv: 0 on 15 x
1-4 for the three switches together. (4) Audit (Leuctra 1-8, final set incl. 10.2): face3 0.93 (0.41) -> 0.95
(0.49), face3_pct 22.5 (8.5) -> 30.1 (9.0), spread 10.9 (7.5) -> 10.5 (9.1), idle_off 0.07 -> 0.06, drift_idle 0
-> 0, edge 0.01 -> 0.01: within one seed sd.

**The pursuit risk.** When the army does break, the general-retreat Withdraw (3000 m along the retreat bearing)
replaces the allies' camp order and the standing army drain (m_army_drain x demoralization) takes the allies from
morale ~0.7 to rout in ~5 minutes without contact (seed 3: allied body 6 Steady 0.67 at 13:44, Wavering 13:50,
Routing 13:53); they run off the south edge and offmap_pursuit cuts them down (seed 3: pursuit casualties 7,278;
allies dead 0.33). Paus. 9.13.11 has the allies losing none. This exists in the base (allies_dead > 0.04 in 3/8
base seeds: 0.46, 0.39, 0.28) and the new breaks add it to more runs (24 seeds: pass 62% -> 58%). Tried and
dropped: a side `refuge` at the camp (Xen. 6.4.14 [V, Perseus]: "crossed the trench which chanced to be in front
of their camp ... the camp ... was not on ground which was altogether level, but rather on the slope of a hill").
With it the fugitives stop at the camp 600 m from the line and are ridden down there (allies dead 0.36-0.62 in 6/8);
the engine's refuge has no notion of a defended camp. The root is the standing army drain turning an ordered
withdrawal into a rout (`army_news`, the one-time shock, is off), which the cohesion/morale owners hold; open.

### 10.2 Root cause 3: the Boeotian horse's re-form order licensed a follow-up onto the Spartan foot (landed, engine)

**Claim.** In P1 the Boeotian horse rides on after the beaten Lacedaemonian horse to ~60-100 m from the
Spartiates, is charged by them and breaks, and in seeds 1 and 4 flees north through its own Sacred Band (Band
cohesion 1.00 -> 0.00 before Pelopidas' charge). The path is not the break-before-contact code alone. Trace
(seed 1, debug prints since removed): t=96 s, Boeotian horse 2's charge breaks Lacedaemonian horse 1
(combat.rs break_before, which always sets Pursuing; the attack order says `pursue: false`); t=100 s, both
Boeotian squadrons take up the pursuit through the follow-up roll (tactics.rs) with ordered=true, told=false,
p=0.9: the scripted re-form order ("clear the column's front and re-form on its outer flank", [D], triggered by
the Lacedaemonian horse half routed) has replaced the attack order, says nothing about pursuit, and the side's
`limited` doctrine exempts only a body ordered to hold, not one under a move order. At t=164 s the Spartiates'
charge breaks Boeotian horse 1 (cv_halt_k: horse not coming on).

**Fix.** `move_follow_k`: under a limited doctrine a body marching under a move order follows up only a foe it was
itself fighting, as a holding body already does (the follow-up secures one's own victory; an order to re-form,
change front or take post is not a licence to leave the march after routers passing by).

**Counterfactuals**, seeds 1-8 on 86b19ed (Boeotian horse broken by the Spartan foot: runs; Band cohesion at its
first contact; winners):

| | horse broken by foot | Band cohesion 0.00 at contact | winners B:S |
|---|---|---|---|
| base | 3 runs (5 squadron breaks) | 2 runs (s1, s4) | 7:1 |
| move_follow_k | 0 | 0 (0.59-0.98) | 5:3 |
| diagnostic, data only: re-form order with `pursue: false` (unsourced, not landed) | 0 | 0 | 6:2 |
| no_pursue_bb_k alone (break_before obeys the ban; on edec7e2, base there 6:2) | 1 run | 0 | 5:3 |

The diagnostic gives the same P1 as the engine rule, which is the check that the re-form order's follow-up is the
cause. **Gate:** 15 x 16 seeds -3.0 (thr 20): Agincourt -1.1, Cynoscephalae -1.4, Leuctra -0.4 (73.6 -> 73.2), Pydna
-0.2, the other 11 within 0.05 (10 bit-identical); inv 0 on 15 x 1-4. Leuctra pass rates (16 seeds): boeotian_win
88 -> 69%, spartan_army_breaks 50 -> 62%, spartan_allies_dead 25 -> 44%, lc_d2_spartiates 50 -> 56%. Audit seeds
1-8: face3 0.76 (0.40) -> 1.12 (0.46), face2_pct 26.8 (4.9) -> 33.6 (4.5), spread 9.9 (7.9) -> 11.1 (6.2),
idle_off 0.07 -> 0.09, drift_idle 0 -> 0. The facing rise is the Boeotian horse riding back to its re-form point
with the enemy behind it, where before it was routed (fugitives are not counted); face3 is within one sd,
face2_pct ~1.4 sd. **Masked mechanism:** the Boeotian win rate falls because the horse's sacrifice used to draw the
Spartiates forward out of their line (seed 1: the Spartiates' cohesion at the column's contact 0.66 in the base,
0.98 now); the column must now beat a formed Spartiate front, which is the open P4 problem (depth, section 6).

**Not landed, parked** (/tmp/claude-0/dpm/leuctra_paused_bb_outrun.patch, on 86b19ed):
- `no_pursue_bb_k` (break_before obeys a pursuit ban or a 'never' doctrine): with horse_outrun_k 15 x 24 -2.3
  (thr 16), but inv fails: Cannae seed 1, 45 pair-minutes of loose-body overlap (Velites 1 among the centre
  maniples, give_way onset, t 2924-2974 s; 0 in base). That overlap class is the loose-body/give_way fault another
  agent owns; the switch only changes the trajectory that exposes it. Re-gate once that lands.
- `horse_outrun_k` (horse moving away from charging foot it can outrun draws off, horse_shy; Xen. Anab. 3.2.19 [V,
  Perseus]: "in one point alone your horsemen have the advantage -- flight is safer for them than it is for us"):
  with move_follow_k it changes no Leuctra run at 8 seeds (the horse is no longer near the foot); its own gate was
  stopped part way to make room for move_follow_k.

## 11. Adversarial review of 86b19ed and 70405d2 (arv_, 2026-12-04; traces on 70405d2, gate on 784f473)

Binary fastrel; exploration at 16 seeds (Leuctra, Agincourt, Cynoscephalae, Pydna), decision at 24. Debug prints
used for the traces below lived in a scratch worktree only (BSIM_ARV: army_rule's frac, theta, reserve, committed
strength every 30 s; BSIM_ARVMF: every follow-up roll that move_follow_k turns from 'ordered' to temptation).

### 11.1 reserve_order_k: confirmed

Counterfactual, Leuctra 16 seeds on 784f473, one switch off at a time (army break time, s after 12:59):

| | breaks | seeds that change |
|---|---|---|
| all on | 11/16 | |
| reserve_order_k 0 | 10/16 | s7 2520 -> none, s9 1620 -> 3480, s14 6510 -> 8160 |
| reserve_will_k 0 | 11/16 | none (bit-identical: the will term is inert at Leuctra on this main) |
| army_rout_k 0 | 11/16 | s2, s5, s7-s11, s14, s16: 1-15 min later |

Trace s7 with reserve_order_k 0: from 14:12 the Spartan frac stays at 0.437 against rule_theta 0.68-0.69 =
0.36 x (1 + 1834/2067); 1834 is the seven allied bodies standing at the camp under their withdraw order. With the
switch the reserve drops to the Lacedaemonian rear bodies and the army breaks at 13:42 (42%). The claim holds: the
reserve term, and only the allies in it, held the threshold up. Caveats (not refutations): the formula's reserve
multiplier is uncapped, so 7,000 uncommitted allies against 2,300 committed Lacedaemonians nearly double theta
before any order; and the allies' withdraw trigger (`routed spartan_army 0.3 or leader_lost`) has a threshold no
source gives (Xen. 6.4.14 says only "when they saw the right being pushed back") [U]. reserve_will_k is the sourced
statement of Xen. 6.4.15 but moves no Leuctra run; it extends unwilling_k's w (no parallel rule). reserve_order_k
extends the reserve definition army_rule already has (free to march where the general sends it); the nearest
existing notion, `left` (left the field by order), drops a body from the army count altogether, which a withdrawing
body has not done, so it is not a duplicate.

### 11.2 army_rout_k: confirmed (sourced), the cost is elsewhere

The project's source for the rule, morale_cohesion.md 8, defines the army state as "the fraction of frontline units
in Routing or Broken, weighted by their combat value": Routing and Broken count alike, whole. Nothing supports 0.5.
The 25-40% threshold is calibrated on units broken (army_rule 2's count); army_rule 1 mixes it with the casualties
of standing bodies, which is the open approximation, not the routing weight. Where the -4.7 comes from (16 seeds,
army_rout_k 1 vs 0, same winners 13:3 and 12:4):
- Agincourt s15: French break 11:31 (53%) instead of 11:53. Per-command count at 11:30: van_a 1231/1653 vs 960, i.e.
  the vanguard bodies already in rout; the mounted wings add 273+367 of 780 either way. The break is inside the
  graded window (11:30-14:30); what is lost is disp_main_1145 (75 -> 44%) and fr_captured_total (38 -> 12%): the
  general retreat empties the press before the main battle is in it. The divergence underneath is the French
  vanguard routing as bodies at ~11:10-11:28, where the sources have it packed and unable to fly ("the living fell
  on top of the dead"); that is the cohesion-collapse / press mechanism others own, which a half count was hiding.
- Cynoscephalae: the Macedonian army breaks 1-15 min earlier, fewer killed (cyn_mac_killed 19 -> 6%, mac_losses 56 ->
  44%): the killing after the break, not the break, is short.
Verdict: the switch is the rule's own definition; the score drop is masked divergences (vanguard rout in the press,
post-break killing), not a compensation. Minor: the old-rule count above army_rule (sides.bad_frac, read only by
army_news' rally odds) still uses 0.5; inert while army_news is 0.

### 11.3 move_follow_k: wrong as implemented (keyed on the mode, not the order); fixed

The claim is "a body under a move order". The code tested the body's Mode::Move, which command.rs also sets on a
relieving line under an attack order while it comes up to the interval (relief_iv_k, relief_line_k >= 2). Every
roll the switch changed, 15 battles x seeds 1-8 with move_follow_k 0 (MF log, distinct body/foe pairs):

| battle | body (command order) | foe | historical? |
|---|---|---|---|
| Leuctra | Boeotian horse (Move: re-form) | Lacedaemonian horse | the intended case |
| Agincourt | English archers, Camoys (Move: advance to bowshot) | French van/main, army broken | English stood (Gesta 13): consistent with hold |
| Waterloo | Domon, Subervie chasseurs (Move) | routing Prussian hussars | marginal; no score change |
| Cynoscephalae | Macedonian left tail (Move: march column) | a routing elephant | correct to suppress |
| Cynoscephalae | Roman ala sinistra triarii/principes (**Attack**, relief Move) | broken Macedonian right | Romans followed up (conduct P4-P5, Polyb. 18.26 [S]) |
| Pydna | legio I/II, alae triarii/principes (**Attack**, relief Move) | broken phalanx, army broken | the slaughter of the phalanx (conduct P6, Livy 44.42 [S]) |

So the switch also took the sourced follow-up from the Roman supporting lines at Pydna and Cynoscephalae. Fix: the
test keys on the command's order being a move order (and the body in Move mode). Counterfactual, 16 seeds (historical
fidelity score): Pydna
77.8 (as landed) / 77.7 (switch off) / 77.7 (fixed: same as off); Cynoscephalae 69.9 / 70.7 / 70.3 (half restored:
the rest is the Macedonian march column, correctly suppressed); Leuctra and Agincourt identical to as-landed (P1
fix kept: horse broken by foot and Band zeroed unchanged). Gate (battle fidelity): 15 x 8 seeds, 13 battles bit-identical, and
Cynoscephalae and Pydna to 24 seeds: summed +0.25 (thr 16; Cynoscephalae 77.17 -> 77.32, Pydna 87.82 -> 87.92), same
winners. Equivalence: the final code at default equals the A/B variant on 15 x seeds 1-4 (identical runs). Inv 0 on 15 x seeds 1-4.
Audit seeds 1-4 (mean, sd): Pydna face3 7.03 (0.82) -> 6.53 (1.32), idle_off 2.44 -> 2.02, holes 2.23 -> 2.10, drift_idle
unchanged; Cynoscephalae face3 9.95 -> 9.81, idle_off 1.14 (0.28) -> 1.25 (0.49), edge 0.51 -> 0.43: within the seed sd.
Written insert-only (a second `holding` line), so the 70405d2 lines stay. The
principle-3 question: the switch extends the existing hold exemption, it adds no parallel rule.

### 11.4 The pursuit risk: the post-break +0.8 standing demoralization, not army_news as such

Trace, seed 9 (army breaks 13:27): allied hoplites 3 at morale 0.77, Steady, nearest enemy 445 m, marching to the
camp under its withdraw order. At the break: -0.14 (the one-time 0.15 x (1.3 - 0.6q) shock), then drain column A
0.04/min with every other column 0 (no loss, no fire, no contagion; recovery +0.01-0.02/min); Shaken 13:32, Wavering
13:36, Routing 13:40 at the trench, nearest enemy 437 m. The allies are cut down after that (spartan pursuit
casualties 7,461 in that run). Counterfactuals, Leuctra 16 seeds (allies dead median / pass; army breaks;
k_no_camp_fight pass):

| | allies dead | army breaks | camp fight check | break times |
|---|---|---|---|---|
| base | 0.274 / 44% | 62% | 44% | |
| army_news 1 | 0.001 / 75% | 38% | 19% | changed (the bundle moves the break too) |
| m_army_drain 0 | 0.007 / 62% | 44% | 31% | changed (pre-break drain too) |
| no +0.8 at the break (scratch toggle) | 0.047 / 50% | 62% | 38% | identical, all 16 seeds |
| demoralization decays (900 s) without army_news | 0.003 / 62% | 56% | 31% | changed |
| general retreat keeps the allies' camp order | 0.357 / 38% | 62% | 44% | identical: not the cause |

The underlying factor is that the army break adds a permanent, undecaying, distance-free +0.8 to the side's
demoralization, which m_army_drain turns into -0.048 morale/min on every body for the rest of the day, in or out
of contact: any formed body in an ordered withdrawal is routed in ~10-15 min. Only the +0.8 counterfactual leaves
every break time unchanged, so it isolates the factor; army_news (19 read sites, -53.4 suite) removes it along
with much else. Its proper form already exists in the engine: a one-time, distance-weighted news shock (news_shock,
the army_news elite shock) with the level decaying over demor_decay_s. Not landed here: it changes every battle's
post-break phase, so it needs its own suite gate by the morale owners. Note the cost it uncovers: with the allies
alive, k_no_camp_fight falls (the Boeotian follow-up reaches the camp and fights the standing allies; Xen. 6.4.14:
the Thebans did not storm it) and the side's dead fall to 0.05-0.06 against Xenophon's ~0.09-0.12, because the
Lacedaemonian wing dies too little (0.23 against 0.39-0.50) once the allies' deaths no longer fill the total.

## 12. The army break as news (bn_, 2026-12-04; on eb95df5)

### 12.1 Root cause, and what more the trace shows

11.4 isolated the army break's undecaying +0.8 demoralization (x m_army_drain 0.06 = -0.048 morale/min on every
body for the rest of the day). The same level has two other undecaying inputs under army_news 0: the chief's loss
(command.rs leader_lost_shock, +1.5 x shock: 0.45 killed, 0.375 fled) and an elite body's rout (+min(8 x share, 0.3)).
Traces on eb95df5, Leuctra (fastrel, `--trace`, drain columns A = army term):

- s9, break 13:27 (1620 s): with only the +0.8 replaced (the break as a one-time news shock, below) the allied
  hoplites 3 still rout at 14:10, 445-1,065 m from any enemy: the A column is 0 until 13:50, then 0.02-0.06/min
  from the king's death and the Spartiates' rout (elite), morale 0.76 -> 0.45 in 18 min with every other column 0.
- s15, break 13:43: Cleombrotus killed 13:26 (+0.45, A 0.02/min) drains the allies from 0.77 to 0.48 before the
  break, 400-530 m from the nearest enemy; the +0.8 then routs them in a minute (base), or the level does in 9
  (+0.8 replaced, the chief's 0.45 kept).

So the factor is the undecaying side level, read every minute by every body at any distance; the +0.8 is its
largest increment. Its sourced form is already in the engine (army_news): the kept level decays over demor_decay_s
(morale_audit.md 1(c): "if a lasting level is wanted, it must decay (tau ~ 10-20 min)") and a disaster is a
one-time news shock (news_shock) in the contagion shock's form, by sight and by word.

### 12.2 Sources: how the news of a defeat reached bodies away from the fight

No source gives a number. What they give is the form: formed bodies out of the fight learnt of the defeat by sight
or by word, and withdrew formed; they did not dissolve where they stood.
- Xen. Hell. 6.4.14 [S, conduct/leuctra.md, re-read 2026-11-30]: the left, 'when they saw that the right wing was
  being pushed back, gave way', crossed the trench and 'grounded their arms at the spot from which they had set
  forth'; Paus. 9.13.11 [S]: some allies 'took up no dead at all, as not a man of them had fallen'.
- Livy 22.6.8-9 [V, Latin, LacusCurtius text cached in /tmp/claude-0/dh_src/liv22.html]: at Trasimene the 6,000 of
  the van, on a hill, 'clamorem modo ac sonum armorum audientes, quae fortuna pugnae esset neque scire nec
  perspicere prae caligine poterant'; when the fog lifted and showed the ruin, 'sublatis raptim signis quam
  citatissimo poterant agmine sese abripuerunt' (took up their standards and got away in column).
- Livy 22.50.4-11 [V, same text]: at Cannae the men in the two camps, intact, sent messages and debated; 600 broke
  out 'cuneo facto' and with 'alio magno agmine' reached Canusium unharmed.
- Xen. Anab. 2.1.2-3 [V, Dakyns, via leader_news_report.md]: the Greeks were ignorant of Cyrus' death until
  messengers came at daybreak.
- morale_cohesion.md 5 (one-time 0.05-0.10, saturating; continuing 0.02/min only while friends in view run) and 8
  (5-10 min for information to propagate): the size and the delay, both rated low confidence by the note itself.
Sizes: the break's shock m_contagion_shock x min(4 S, 2), S = the lost-or-fleeing share that broke it (the elite
news' form, army_news); decay demor_decay_s 900 s (morale audit 1(c), 10-20 min). Both [U].

### 12.3 The mechanism (`break_news_k`, landed off)

With army_news 0 and break_news_k 1, at the army break: no +0.8 and no distance-free 0.15 x (1.3 - 0.6q); instead
add = m_contagion_shock x min(4 S, 2) (S = the break's own lost-or-fleeing share) goes to the side's level and to
every body through news_shock(by sight: full within the era sight radius of the fleeing bodies' centre, r/d beyond,
unseen d / courier later); from the break on the side's whole kept level decays with demor_decay_s (the army_news
decay line). Everything before the break is untouched, so every break time is identical by construction (checked:
15 x 24 seeds, all RUN break times equal). break_news_k 2 also decays the level before the break (1(c) in full):
measured on Leuctra 16 seeds and 15 x 4 (-12.7, Pydna -4.3); it moves break times (Leuctra s5 5160 -> 7020, s6
6330 -> 9930, s11 7410 -> none), not gated further.

Leuctra, 16 seeds per seed (base / break_news_k 1): allies dead s9 0.422 -> 0.000, s7 0.387 -> 0.000, s5 0.422 ->
0.091, s14 0.382 -> 0.060; but s2 0.002 -> 0.268, s6 0.127 -> 0.406, s15 0.012 -> 0.277: in base those allies routed
at the break and ran off the map; now they withdraw formed under the general retreat, reach the south edge (y 2998)
and are caught there by the Theban column, still under its attack order (s2 trace, 14:44-14:58: column in Melee with
allied hoplites 3 at (636, 2998), 600 m beyond the camp). That is the k_no_camp_fight fault 11.4 foresaw, now in a
new form: nothing stops the column's attack order once the army has broken and the enemy withdraws formed.

### 12.4 Gate (local, pod unreachable; fastrel, one.sh)

15 battles x 24 seeds (6 chunks of seeds 4C+1..4C+4), battle fidelity, base = break_news_k 0:

| battle | base | break_news_k 1 | delta |
|---|---|---|---|
| agincourt | 84.08 | 84.87 | +0.78 |
| austerlitz | 77.07 | 74.83 | -2.23 |
| cannae | 77.63 | 77.45 | -0.18 |
| cowpens | 69.73 | 69.95 | +0.22 |
| cynoscephalae | 77.28 | 75.77 | -1.52 |
| gaugamela | 81.97 | 81.03 | -0.93 |
| hastings | 62.80 | 62.42 | -0.38 |
| hydaspes | 77.25 | 75.85 | -1.40 |
| leuctra | 72.05 | 72.47 | +0.42 |
| marathon | 84.42 | 85.15 | +0.73 |
| pharsalus | 83.67 | 83.72 | +0.05 |
| pydna | 87.92 | 84.60 | -3.32 |
| thermopylae | 79.18 | 79.18 | +0.00 |
| waterloo | 80.98 | 80.85 | -0.13 |
| zama | 80.60 | 80.00 | -0.60 |

Summed -8.50 (threshold 16): not WORSE. Winners identical in all 15 (Cowpens US 20 -> 21 of 24).
Inv (variant, seeds 1-4): 0 on Agincourt, Austerlitz, Cannae, Cowpens, Cynoscephalae, Gaugamela, Hastings, Hydaspes (the other seven still running at landing; at the default the code equals main). Realism audit, seeds 1-8 (mean, base sd ->
variant), stopped after four battles because each was worse past one sd on the eval's own facing measure:
Agincourt face3 0.73 (0.18) -> 1.56, spread 15.6 -> 24.8; Austerlitz face3 4.44 (0.60) -> 6.48, idle_off 0.46 ->
0.79; Cannae face3 3.22 (1.57) -> 7.59, blob 25.6 -> 30.4; Cowpens face3 1.88 (0.52) -> 2.53. Breakdown of the
Cannae s1 face3 hits: before 08:23 (the break) identical (915 each); after it, base 663 / variant 2,562, the bulk Roman
Principes, Triarii, Allied and Hastati bodies 'Moving' with their backs to an enemy within 400 m: the beaten army's
formed bodies marching off under the general retreat order (OrderKind::Withdraw, 3,000 m to the rear), which in base
had routed (fugitives are not counted). So by the adoption rule (audit worse) the switch is **not adopted**; it lands
at 0 for the owners of the general retreat and of the post-break killing. Equivalence: at the default the code is
bit-identical to main (12.6).

### 12.5 Every battle that moved: what the drain was doing

Per-seed traces, seeds 1-4, base / variant (break times equal in every row; `run` summaries):

| battle | beaten side lost (s1-s4) | pursuit casualties s1 | historical |
|---|---|---|---|
| Pydna | 72-86% -> 44-52% | 10,245 -> 1,358 | 20,000-25,000 dead, ~11,000 taken (Livy 44.42, Plut. Aem. 21; conduct/pydna.md) |
| Cynoscephalae | 83-88% -> 38-42% (s4 31 -> 28) | 11,182 -> 1,549 | ~8,000 dead, at least 5,000 taken (Polyb. 18.27.6; conduct/cynoscephalae.md) |
| Cannae | 55-94% -> 51-73% | 35,915 -> 9,486 | 55-90% killed or taken (crosscheck) |
| Gaugamela | 66-68% -> 30-44% | 25,980 -> 2,288 | pursuit to Arbela (Arrian 3.15 [S]) |
| Hydaspes | 72-84% -> 40-70% | 21,634 -> 9,162 | heavy (conduct/hydaspes.md) |
| Austerlitz | 28-38% -> 23-33% | (captured 11,198 -> 7,361 s1) | the Allied left routed at the ponds |

Snapshots, seed 1: the beaten side's formed bodies at the moment of the break, by nearest enemy, share routed
within 30 min (base -> variant): Pydna in contact 96% -> 67%, under 300 m 74% -> 26%; Cynoscephalae in contact
36% -> 9%, under 300 m 22% -> 12%, over 300 m 10% -> 0%; Gaugamela under 300 m 80% -> 0%, over 300 m 38% -> 0%;
Cannae in contact 40% -> 45%, under 300 m 31% -> 23%. The army drain was 21-42% of the beaten side's morale loss
before routs in base (Cannae 21%, Pydna 31%, Cynoscephalae 35%, Gaugamela 42%, Hydaspes 30%) and 2-15% in the variant.

Verdict per mover. The fall is the removal of a mechanism with no source (a distance-free, undecaying drain), so
the score it carried was masking:
- **Pydna (-3.3), Cynoscephalae (-1.5), Hydaspes (-1.4), Gaugamela (-0.9): masked.** The slaughter of a beaten
  army is in every source, but the engine's way to it was the drain, not the press. In contact at the break the
  phalanx still routs 67% of the time (Pydna) and only 9% at Cynoscephalae, where Polybius has the Macedonian
  right taken in the rear by the twenty maniples (18.26) [S]: right_routs pass 75% -> 17% at 24 seeds. What is
  missing is what turns a formed body that cannot hold or retire into fugitives -- a rear or flank attack on a
  phalanx engaged to its front, a body ordered to withdraw while in hand contact -- not a drain at any distance.
  The pursuit model only goes after fugitives (army_pursuit_k targets `fleeing()` bodies), so a beaten body that
  stays formed is never ridden down; history has the victors' horse riding down bodies as they broke up.
- **Austerlitz (-2.2): masked.** left_wing_routs 100% -> 0% (s1-s4): Buxhowden's columns no longer rout after the
  army break at 12:40-13:33; historically they were cut off from the Pratzen and broke under attack from front and
  rear (owned by the Austerlitz agent).
- **Cannae (-0.2): partly masked.** rom_losses pass 83 -> 46% (24 seeds); the encircled mass still routs in
  contact; the bodies outside the ring now withdraw formed.
- **Agincourt (+0.8), Marathon (+0.7): real.** Marathon k_pursuit_sea 33 -> 88%: the Persians no longer all run
  from the drain before the Greek wings are on them; Agincourt en_losses up, cav_no_line, k_main_press better.
- **Leuctra (+0.4): real, with an exposed fault.** allies_light / spartan_allies_dead pass 38 -> 46%, Paus. 9.13.11.
  Exposed: (a) the column under its attack order follows the formed allies off the field to the map edge and
  fights them (k_no_camp_fight unchanged 46%, now by a different path); (b) the Lacedaemonian wing dies too little
  (lacedaemonian_wing_dead 38 -> 25%, spartiates_dead 21 -> 12%): its post-break toll was the drain's too.

### 12.6 Checks and parked

- Equivalence: break_news_k 0 equals main (eval on Leuctra, Pydna, Cannae, Cynoscephalae x 4 seeds, identical
  output); the renumbered final code at 1 equals the measured variant (Pydna, Leuctra, Cynoscephalae x 4 seeds).
- Not done: the audit on the 11 other battles (stopped: four of four worse); inv on the last seven battles.
- Open for owners: (1) the general retreat: a formed body ordered 3,000 m to the rear turns its back to an enemy
  within 400 m (audit face3); retire_face_k covers only the points' reach; (2) what routs a formed body that is
  struck in rear or flank while engaged, and a body withdrawing out of hand contact (Pydna, Cynoscephalae,
  Austerlitz left); (3) target selection after the break: an attack order still drives a body (the Theban column)
  after a beaten enemy that withdraws formed (Leuctra camp); (4) the chief's +1.5 x shock and the elite level
  before the break (break_news_k 2), which moves break times.

## 13. Deep pass on 0a27861 (lv_, 2026-12-05)

Base origin/main 0a27861 (fastrel, local, pod down). 8 seeds (1-8): battle fidelity 76.6, Boeotian 8 / 8. 24 seeds:
73.8, Boeotian 20 / 24 (per 4-seed chunk 78.1, 75.1, 68.5, 76.9, 76.5, 67.8). Both switches below land at 0, so main's
score is unchanged by this pass (byte-identical evals).
Points lost (eval WORST CHECKPOINTS, median run): cleombrotus_falls 4.2 (12.5%), lc_d4_spartans 2.2, k_refused_wing
1.5, k_column_spartiates 1.2, phys_facing 1.2, lc_d4_allies 1.1; by aspect: disposition 7.0, losses 4.9, contact 4.7,
leaders 4.2.

### 13.1 Where the Spartan dead come from (traces, seeds 1-8)

| | history | sim (8 seeds) |
|---|---|---|
| Spartan side dead | ~1,000 Lacedaemonians, allies few or none (Xen. 6.4.15; Paus. 9.13.11-12) | median 33% of 10,300 (3,400); side lost 69-90% |
| by cause (s1) | | melee 271, pursuit 8,311 |
| who kills (s1, BSIM_DEBUG_PURSUIT) | | on the map 15 (column 12); off the map: Boeotian horse 1 and 2, 0.96 men/s each for 22,096 s (until dark), on the side's stream of fugitives (offmap_pool) |
| allies | stood at their camp | s1: at the camp, Idle, (785,2398) and (1515,2398) at 14:50; army break 14:51; general retreat (3,000 m on bearing 180, off the map) 14:55; morale 0.66 -> 0.14 under the standing +0.8 drain; all seven allied bodies rout at 14:59 and leave the map |
| Spartiates killed on the map | ~400 of 700, in the fight round the king (Xen. 6.4.13-15) | 10-98 (BSIM_DEBUG_CAS, killed share x casualties, seeds 1-8); spartiates_dead median 0.39 is reached only by the off-map pursuit |

So the losses block (4.9 points: spartan_losses, spartan_side_dead, allies_light, spartan_allies_dead) is the
post-break chain of section 12: the undecaying +0.8 routs the allies at their camp and the army pursuit takes them
off the map. With break_news_k 1 (same binary, 8 seeds) the score is 76.7 (allies dead 0.369 -> 0.115, but the
Lacedaemonian wing 0.375 -> 0.265 and spartiates 0.388 -> 0.378): the Lacedaemonian toll was also the drain's.

**A camp refuge is a trap (data test, not landed).** The Spartan side given its camp as refuge (Xen. 6.4.14 [V]:
'crossed the trench ... grounded their arms at the spot from which they had set forth'; (1300,2450), r 200):
8 seeds 75.7, with break_news_k 1 75.5; Spartan side lost median 98% / 91%. Trace s6 (break_news_k 1): the column
and the Band follow the fugitives into the camp (14:32-14:47), the fugitives circle the refuge point unable to rally
(enemy within reach), and twelve bodies 'lay down their arms' at 14:40-14:53 (morale.rs surrender_phase,
BSIM_DEBUG_SURRENDER: blocked and/or cut off with enemy horse within 100 m), ancient quarter 0.35 spared. A refuge
has no defence in the engine: men at their own camp count as cut off, and pursuit does not stop at a camp held by
formed friends. Not landed; the side refuge stays out.

### 13.2 Cleombrotus' hazard

BSIM_DEBUG_LEADER, seeds 1-8: his summed hit chance over the battle is 0.05-0.50 (median ~0.2): 196-3,428 rolls
while he stands with the Spartiates (Melee), the front band's loss rate x chief_shield_k's household share. The
Spartiates' melee casualties are 68-155 a run (s1, s3, s5, s8) over 40-130 min: the front takes few blows, as in
section 8. Killed: s2 13:26 only; wounded s4 15:22, s8 15:16. The hazard is consistent with the killing round him;
the killing is the P4 problem (sections 6-8), not a fault of the leader model.

### 13.3 Root cause found: a 'keep' attack re-read its arrangement at every retarget (engine, landed at 0)

**Claim.** command.rs `distribute`, deploy 'keep': each body's station is the target plus its offset from the
command's centroid, re-read from where the bodies stand at every retarget of an attack on a named enemy (every 90 s).
While part of the command is held in a fight short of the target, the centroid lags, and every free body's station
moves on by the whole lag, again at each retarget, without bound.

**Trace (s1).** spartan_allies attack boeotian_right (13:02, sourced Diod. 15.55.3). Allied hoplites 6 and 7 are held
on the column's flank at y 1655; 3-5 reach the refused wing at y ~1000; the allied centroid stays at y 1130-1210,
170-220 m short of the target (the wing's centroid, y 982). Allied hoplites 1: position / station

| t | pos | station |
|---|---|---|
| 13:30 | (852,1022) | (825,975) |
| 13:36 | (668,798) | (647,767) |
| 13:39 | (605,682) | (583,656) |
| 13:42 | (558,585) | (538,562) |
| 13:44 | (543,535) | (555,445) |

450 m beyond the wing it was sent against, until the withdraw order at 13:48 brings it back facing away from the
enemy (13:50-14:00). In an approximate recount of phys_facing from the s1 snapshots (formed, out of melee, more than
60 deg off the nearest free enemy within 400 m), allied hoplite bodies are 73 of the 788 body-minutes counted.

**Fix (`keep_arr_k`, default 0).** The arrangement is fixed when the order is first given (each body's place across
and along the order's front, relative to the aim point) and carried to the new aim point at each retarget, as aim_k
already fixes the aim offset. 0 = old. Byte-identical at 0: battlesim eval 15 battles x seeds 1-4 --json, cmp.
With it, s1: allied hoplites 1 stops at the refused wing ((1048,905) at 13:30, station (1310,983)).

**Effect, not adopted.** Leuctra 8 seeds 76.6 -> 74.5 (one Spartan win); 15 x 4 (seeds 1-4) summed -8.1 (threshold
40): Leuctra -6.9, Cynoscephalae -3.3, Cannae -2.1, Agincourt -1.3; Thermopylae +2.4, Pharsalus +2.0, Gaugamela +1.8,
Austerlitz +1.4. At Leuctra the runaway body had been out of the fight: with the fix all the western allies close on
the refused wing and the fight goes on longer (lc_d4_spartans better, k_no_camp_fight and ratio worse). The fault is
real; what it masked is the allies pressing an attack they had no heart for (Xen. 6.4.15), the unwilling_stick_k
question of section 7. The gate stops at 4 seeds because the flip would lower the battle it is for.

### 13.4 A camp that protects (`refuge_safe_k`, engine, landed at 0)

**Claim.** The engine's refuge is only where fugitives run (movement.rs) and where they may rally. Nothing in it
is a camp: men inside their own camp count as cut off (surrender_phase: blocked, enemy horse within 100 m), they
keep running away from any enemy within 450 m and circle the refuge point, and pursuers (the follow-up and the army
pursuit) go in after them. A broken army's general retreat also ignores the camp (3,000 m on the retreat bearing).
That is why the sourced camp (Xen. Hell. 6.4.14 [V]) made Leuctra worse (13.1).

**Mechanism (`refuge_safe_k`, default 0).** For a refuge that is a camp (not ships to board): fugitives inside it
stop there, re-form while the enemy is not in hand contact with them, and are never taken as cut off; the follow-up,
the pursuit's 'next fugitive at hand' and the army pursuit do not take a fugitive inside its own camp, and a pursuit
ends when its quarry reaches it; the general retreat of a broken army falls back on its camp. Sources: Xen. Hell.
6.4.14-15 [V] (the Lacedaemonians crossed the trench, grounded arms at the camp; the Thebans did not attack it, and a
truce followed); Caesar BC 3.94-95 [S] (Pompey's men fled into their camp, which was taken only when Caesar urged
his men on: a new order, not the pursuit). Byte-identical at 0 (battlesim eval 15 battles x seeds 1-4 --json, cmp).
Only Marathon has a side refuge today and it is an embarkation refuge (unchanged); Hydaspes' and Pharsalus' are
command refuges that are not ships (the elephants as a 'friendly wall', the hills), so the switch moves those two
(not measured).

**Leuctra, 8 seeds, the camp as the Spartan side's refuge ((1300,2450), r 200; data not landed):**

| | base (no refuge) | refuge | refuge + refuge_safe_k | + break_news_k |
|---|---|---|---|---|
| battle fidelity | 76.6 | 75.7 | 75.1 | 75.3 |
| Spartan side lost p50 | 80.6% | 98.3% | 20.7% | 12.1% |
| allies dead (median) | 0.369 | 0.570 | 0.096 | 0.014 |
| Lacedaemonian wing dead | 0.375 | 0.523 | 0.203 | 0.196 |
| Spartiates dead | 0.388 | 0.577 | 0.303 | 0.142 |
| k_no_camp_fight close | 0.61 | 0.49 | 0.16 | 0.06 |

The massacre at the camp is gone and the allies' toll is Pausanias' (9.13.11), but the Lacedaemonian wing's toll
falls below Xenophon's ~1,000 and the battle scores lower: the base's Lacedaemonian dead were the pursuit's and the
surrender's, not the fight's. k_no_camp_fight is the P4 fight itself still going at 14:30-16:00 (spartan_right_routs
median 14:33-14:40), not a fight at the camp. Every correct change at P5 so far (break_news_k, the camp, a camp that
protects) exposes the same deficit: the killing round the king in P4 (sections 6-8, 13.2). Not adopted; the camp
refuge stays out of the scenario until P4's killing is modelled.

### 13.5 P4: the killing round the king, in numbers (s1, BSIM_DEBUG_MTERMS)

Per tick (dt 2 s) the column's blows on the Spartiates are engaged men (86-132 of the column's front, x 2 fighting
ranks over the contact width) x hoplite melee 0.014 x quality 1.33 x the global melee_mult 1.95 x penetration
0.27-0.38 (blow_pen on the Spartiates' armour) x small terms near 1: about 1.0-1.5 casualties a minute. Over the
whole fight (13:06-14:35) the Spartiates take 51 melee casualties from all the bodies in hand contact with them
(killed share 0.11-0.3), the column 76. The duty (safety_k standoff) term is 1.0 and the column's crowd 0.9-1.0: nothing
Leuctra-specific holds the rate down. The Spartiates' own blows fall to crowd 0.0-0.6 at 13:20-13:50 (packed).
Xenophon's ~400 of 700 Spartiates in the fight round the king (6.4.13-15) is about ten times this rate over the
same hour, or a collapse in which most of them die where they stand. Both are owned elsewhere: the hoplite melee
rate and penetration are the global melee calibration (melee_kill, Ilerda), and the collapse killing is press_k /
collapse_k (the Spartiates rout late, 14:35 in s1, and run; foot chasing foot catches few). The leader hazard
(13.2), the losses block (13.1, 13.4) and k_no_camp_fight / lc_d4_spartans (the fight still going at 14:30) all
follow from this. Not changed here.

### 13.6 Parked from the earlier session and what remains

- `no_pursue_bb_k` and `horse_outrun_k` (dpm/leuctra_paused_bb_outrun.patch, re-applied on 0a27861 without the
  landed move_follow_k hunk): byte-identical at 0; Leuctra 8 seeds 76.6 -> 76.3 / 76.6 / 76.3 (both). The Boeotian
  horse fault they were written for is gone since move_follow_k; horse_outrun_k does not fire. Not landed.
- Open, in order: (1) P4 killing (13.5, melee/collapse owners); (2) the allies' attack on the refused wing pressed
  without heart (k_refused_wing 1.5 points, contact in half the seeds; keep_arr_k exposes it, unwilling_stick_k of
  section 7 is the candidate); (3) section 12's Open 2-3 (the general retreat's facing, an attack order chasing a
  formed beaten enemy); then the camp refuge data with refuge_safe_k and break_news_k together.
