# Unit geometry and deployment data: fix report

Data bug hunt follow-up (2026-12-01). Source of the findings: the data bug hunt (findings 3, 4, 5, 6, 9, 10).
Base for all measurements: origin/main at cfec13b/16ac584 (one displacement path, `spawn_fit_k` on).

## Summary

| Fix | What changed | Where |
|---|---|---|
| Roman file width | `manipular` file_w 1.0 -> **1.8 m** (Polybius 18.30.6-9); Roman lines re-laid in Cannae, Cynoscephalae, Pydna, Zama, Pharsalus | common.json, 5 scenarios, formations_spacing.md |
| Non-Roman sword foot | new formation `sword_order` (the old manipular, 1.0 m) for Iberian scutarii, Libyans and Gauls in line | common.json, ancient.json, Cannae, Zama |
| Formed-order predicate | `FormationDef::formed_order()` (file_w < 2 and not `open`; `open_order` is marked `open`) replaces the `file_w < 1.5` / `<= 1.2` tests in the displacement rules (phys.rs), the physical aspect (fidelity.rs, sim.rs), the formation-change reshape (movement.rs) and the depth bands (world.rs `banded`). Behaviour is unchanged for every formation except `manipular`, which at 1.8 m would otherwise have dropped out of all four | data.rs, phys.rs, fidelity.rs, sim.rs, movement.rs, world.rs |
| `ranks` after a formation change | the scenario's `ranks` are kept per element with the formation they were given for (`Element::spawn_ranks`) and restored when the body is back in that formation, at the start of the change (target footprint) and at its end | world.rs, movement.rs (2 lines), command.rs (1 line) |
| Hollow square | side = men*file_w/(4n) + **n**·rank_d (was 2n·rank_d), switch `square_side_k`, default 1 | world.rs, tuning.rs |
| Skirmisher ranks | open-order ranks set from the ground the body covers, at the skirmish formation's 3 m a man and 4 m a rank, and no deeper than wide | Cannae, Cynoscephalae, Pydna, Zama, Pharsalus, Gaugamela, Hydaspes, Cowpens |
| t=0 overlaps | positions, line lengths and ranks in 12 battles | scenarios |
| Musket muzzle velocity | linear `musket_1750` 300 -> 420 m/s; Napoleonic `musket` 420 made explicit; Graz test-firings cited | linear.json, napoleonic.json, musket_fire.md |
| Roman quality | **not landed** (see below) | - |

## 1. Roman frontage per man

**Text** (Polybius 18.29-30, Paton/Thayer, re-read): 18.29.2 the phalangite "with his arms, occupies a space of
three feet in breadth"; 18.30.6 "in the case of the Romans also each soldier with his arms occupies a space of three
feet in breadth"; 18.30.7 he fights separately, with a long shield and a sword for cut and thrust, so a looser order
is needed; 18.30.8 "each man must be at a distance of at least three feet from the man next him" (and from those in
front and behind); 18.30.9 "one Roman must stand opposite two men in the first rank of the phalanx", facing ten pikes.

**Reading.** The two three-foot spaces are the man with his arms and the clear interval to the next man: 6 ft =
**1.8 m** per file. 18.30.9 fixes the ratio on its own (one Roman to two phalangites of 3 ft). Taylor (2014) reads
Polybius the same way (two distinct three-foot spaces; secondary summary, article not read) and puts the gaps
between maniples at 10-20 m. The 9-ft reading (three feet of gap on each side) is ruled out by 18.30.9. The
research table had quoted 18.30.8 and then recommended 0.9-1.0 m; corrected in formations_spacing.md.
Rank spacing (18.30.8 also gives 3 ft to the man behind) is left at 1.2 m: open item.

**Intervals and depth** (formations_spacing.md, "Manipular intervals and depth"):
- Interval between maniples (or cohorts) = their front: one line retires through the intervals of the next
  (Livy 8.8.9-13); the principes cover the hastati's intervals, except at Zama, where they stood "immediately
  behind" the hastati to leave lanes (Polybius 15.9.7) and the velites filled the lanes (15.9.9).
- Depth: no source gives it. Polybius 3.113.3 calls a maniple made "many times deeper than its front" (Cannae) a
  departure from custom, so each maniple is drawn no deeper than its front in men (Pydna 150 men 12 deep,
  Cynoscephalae 120 men 10 deep, Zama 320 men 17 deep); Cannae 32 deep (about 4 files by 32 ranks a maniple,
  intervals all but closed, first line 1.2 km, within Goldsworthy's 1,050-1,500 m; three lines 128 m deep, keyframe
  130 +- 50).
- Pharsalus: Caesar's 275-man cohorts 17 deep fit the frame (river to horse) with interval = front. Pompey's
  409-man cohorts are drawn 20 deep with closed intervals: Frontinus 2.3.22 gives ten deep [S], which at 1.8 m a
  file needs 3.2 km for the 44 first-line cohorts against the frame's 1.9 km. **Open item: the frame or the depth.**
- Army fronts against the keyframes: Pydna 1.80 km (was 1.55; command centres move <= 95 m, sd 150), Cynoscephalae
  wings 864 m each about the old centres, Zama 2.03 km (was 1.98; principes centres 2292/3308 vs keyframes
  2305/3295), Cannae and Pharsalus unchanged.

The naive change (data_3.patch, file_w alone) gave Pydna 91 -> 53 because the 25 m maniples became 45 m in 38 m
slots. Re-laid, the geometry alone costs Pydna 5.6 points at 4 seeds (below).

## 2. `ranks` after a formation change

Completing a formation change set `ranks` to the formation's default (movement.rs, at the start of the change for
the target footprint and at its end; command.rs `width_in_k` for slot widths). A scenario `ranks` is now kept as
`spawn_ranks = (formation, ranks)` and restored whenever the body is back in that formation. Waterloo seed 1:
the 25e & 45e Ligne mass_column stays 12 deep through the afternoon (was 24 from 14:05). `base_form` is not used for
this because an order rewrites it (command.rs), which first gave a 1-rank column at Austerlitz.

## 3. Skirmisher ranks

The skirmish formation is 3 m a man and 4 m a rank (cav_loose 2.5 and 4). Ranks were chosen as if ranks were 1 m
apart (Cannae velites 40 ranks: 160 m deep, reaching 80 m back through the hastati). Now:
- a screen covers the front of the line it screens: Cannae velites 15 deep (150 x 60 m, x 1985-3185), Balearic
  slingers 10 deep (120 x 40 m); Pharsalus antesignani 4 deep across the horse's 300 m (BC 3.84.3);
- Zama: the velites stand in the lanes (Polybius 15.9.9), one body per lane, a 32 m by 76 m column;
- velites of a Polybian legion stand on their legion's ground (Pydna 11 deep, Cynoscephalae 9 deep);
- other loose bodies are fitted to their slot, no deeper than wide; where that is not enough the line is lengthened
  about its centre (Cynoscephalae and Pydna light infantry 13 deep, Aetolians in two lines of seven, Hydaspes
  Agrianians and archers, Gaugamela light foot and horse archers, Cowpens rifle screen across the militia front).

## 4. Overlaps at t = 0

Friendly body pairs intersecting, all bodies (loose ones too), rectangles unshrunk. "Spawn" is the scenario
geometry itself (positions from the JSON, exact widths); "t=2 s" is the bug hunt's measure, the first snapshot.

| Battle | Bug hunt (212a429) | main cfec13b, t=2 s (spawn) | after, t=2 s (spawn) |
|---|---|---|---|
| Cynoscephalae | 154 | 149 (148) | **0 (0)** |
| Pydna | 101 | 74 (74) | **0 (0)** |
| Zama | 79 | 54 (47) | **0 (0)** |
| Pharsalus | 49 | 36 (28) | **0 (0)** |
| Waterloo | 35 | 8 (8) | **0 (0)** |
| Cannae | 34 | 34 (30) | 4 (**0**) |
| Hastings | 25 | 6 (0) | **0 (0)** |
| Gaugamela | 17 | 8 (8) | **0 (0)** |
| Thermopylae | 13 | 0 (0) | **0 (0)** |
| Cowpens | 3 | 3 (3) | **0 (0)** |
| Hydaspes | 4 | 2 (2) | **0 (0)** |
| Leuctra | 2 | 0 (1) | **0 (0)** |
| Agincourt, Austerlitz, Marathon | 0 | 0 | 0 |

Cannae's 4 at t = 2 s are crescent bodies that turn up to 14 deg toward the Romans in the first tick, with 1-2 m
between them; at spawn the crescent is clear. `spawn_fit_k` (now on) had removed the formed overlaps by deepening
bodies; the layouts above need no fit.

Changes outside the Roman lines (each body carries a `layout_note`):
- Cynoscephalae: Thracian/Illyrian and left light infantry 13 deep on longer lines; Aetolian foot 19 deep in two
  lines; Athamanians 15 deep ending where Legio II begins; mercenary hoplites' line 170 m; the left wing's horse on
  the outer flank of its light infantry (both had been drawn on x 5000-5370); the left phalanx's columns of route
  84 m apart (77 m deep at 80 m left 3 m, and the arriving columns closed into each other).
- Pydna: Macedonian and Roman horse 4 deep (Asclepiodotus 7.4: "the depth will have to be fixed at three or four
  horsemen"); light infantry 13 deep; the right light infantry 35 m forward of the horse it shared ground with;
  Paelignians, river-guard cohorts and Nasica's reserve laid like the legions (Nasica in two lines of ten).
- Zama: elephants on 2.4 km ("in front of the whole army", Polybius 15.11.1; 20 bodies of 4 beasts at 30 m);
  Balearic slingers 6 deep; Ligurians and Celts 6 deep in their half-lines; Laelius, Masinissa, the Numidian allies
  and the Carthaginian horse on lines long enough for their bodies.
- Gaugamela: hypaspists 16 deep (the 16-deep line of grading gau_d0630_mac_phalanx; 84 m in their 85 m slot);
  hoplite and light lines lengthened about their centres.
- Hastings: the English lines lengthened by 2-4 m (bodies were 0.03 m too wide for their slots); Norman archers and
  infantry lines lengthened; the duke's second echelon behind the first (it stood abreast of it) and behind the
  Bayeux retinue.
- Waterloo: three limbered grand-battery batteries moved into the intervals between d'Erlon's columns; single
  bodies relaxed apart along their lines by the least movement (5 m interval, Dundas 1795); the largest moves are
  the 2/Coldstream (196 m toward Hougoumont), Guard heavy cavalry (up to 143 m) and Halkett's and Ompteda's brigades
  (50-95 m). Maitland's centre moves 12 m (keyframe sd 80).
- Thermopylae: the Persian waves two abreast and two behind across the 165 m between sea and cliff (four abreast they
  stood in the sea and on the cliff); the Arcadians one behind the other at the Middle Gate.
- Leuctra: both cavalry lines long enough for their squadrons; the outer Lacedaemonian mora 1 m right.
- Hydaspes, Cowpens: line lengths.

No keyframe front or depth had been derived from the old layouts except where noted above (Cannae legion depth
130 m and fronts 420 m, Hastings fyrd fronts 267 m and Gaugamela's phalanx front 850 m still hold).

## 5. Hollow square

A square of n ranks and outer side L holds 4n(L - n·rank_d)/file_w men, so L = men·file_w/(4n) + n·rank_d; the
code added 2n·rank_d (500 men 4 deep: 26.8 m instead of 22.8 m, area +38%). Fixed behind `square_side_k` (default 1).

## 6. Consistency

**Muzzle velocity.** Krenn, Kalaus and Hall (Material Culture Review 42, 1995; text read, table not): the Graz
test-firings of 13 genuine 16th-18th century arms averaged 454 m/s, ten between 400 and 500 m/s. Both smoothbore
muskets now carry 420 m/s with this source (musket_fire.md 1c). The firegeo.rs comment cited "400-450 m/s:
musket_fire.md" for a figure the note did not contain; it now does. No training battle uses `musket_1750`.

**Roman quality: not landed.** Cynoscephalae and Pydna override `roman_legionary` quality to 0.65-0.7 and
`roman_triarius` to 0.8, while Caesar's veterans (experience 0.9-0.95) and the Zama legions keep the type values
0.55/0.75. Quality is the type's training and arms; the battle's service is `experience`, which the engine already
uses beside quality in the morale, melee and fire formulas, so the overrides count the veterans twice. Removing
them (the consistent fix; patch kept) costs Pydna another 8.3 and Cynoscephalae 3.9 points at 4 seeds and turns
Pydna into a 2-2 split of winners: see A/B. That is a large drop, so it is reported, not landed.

## A/B (pod, 4 seeds, base = main at cfec13b+2f40035)

| Battle | geometry (landed) | + Roman quality to type values |
|---|---|---|
| Cannae | +3.7 | +3.7 |
| Zama | +3.9 | +3.9 |
| Thermopylae | +2.3 | +2.3 |
| Austerlitz, Cowpens | +0.1 | +0.1 |
| Agincourt, Marathon | 0 | 0 |
| Cynoscephalae | -0.9 | -4.8 |
| Pharsalus | -1.4 | -1.4 |
| Waterloo | -1.5 | -1.5 |
| Leuctra | -2.0 | -2.0 |
| Hastings | -3.1 | -3.1 |
| Gaugamela | -3.5 | -3.5 |
| Hydaspes | -5.3 | -5.3 |
| Pydna | -5.6 | **-13.9** |
| **15 battles** | **-13.2** (inside the 4-seed band, 40) | -25.4 |

Micro tests that use legionaries: archers_vs_testudo +2.9, interp_cannae_crush +3.3, rear_dissolves -7.1,
triplex_vs_deep_line -6.8, horse_archers_camel_resupply -7.3 (the legion's front per man halved; the tests'
geometry has no overlaps at spawn).

Physical aspect (local, the same 4 seeds): Cannae 53 -> 73, Thermopylae 75 -> 88, Zama 68 -> 76, Hastings 77 ->
79; hard friendly-overlap violations per run Cannae 17.5 -> 0.5, Zama 0.75 -> 0, Thermopylae 1 -> 0, Pharsalus
11.8 -> 7, Cynoscephalae 25.5 -> 17.5; Pydna 40 -> 50 (hastati and principes during the phalanx's push, below).

**The mechanism Pydna exposes.** With the Polybian file, each Roman faces two phalangites and ten pikes, as
Polybius says. In the runs the legions never get into the phalanx (pd1610_leg1/leg2: the legions stand at y ~2880,
pushed back, against y 2650 inside the phalanx), so the outcome rests on the per-man fight in front of the pikes,
which only the inflated quality wins. Historically the phalanx lost its order crossing broken ground and the
cohorts went into the gaps (Plutarch Aem. 20.4-9, Livy 44.41). The missing mechanism is the phalanx's loss of
cohesion and alignment over the rocky band and the Romans' entry into the openings; the 0.7 quality was standing in
for it.

## Realism audit (seed 1, scripts/analysis/realism_audit.py, every 60 s, sums over the 15 battles)

overlap 15.2 -> 8.0, rout_thru 3.4 -> 2.9, face_pct 369 -> 362, blob 43 -> 36, holes 20.5 -> 18.4; worse: xcross
0.65 -> 3.31 and shape 8.3 -> 10.2. Pydna overlap 8.3 -> 0.2 and Zama 2.6 -> 0.05; Cynoscephalae 0.1 -> 1.8,
Hastings 0.6 -> 2.4 and Pharsalus 0.0 -> 0.4 are movement-phase overlaps (Roman triarii and principes crossing
during reliefs and pushes; Norman archers retiring through their infantry). (Measured on 2f40035, before
cfec13b's displacement path; the in-engine invariants below are on the current main.)

## Physical invariants test (crates/sim/tests/physical_invariants.rs, 118 runs)

Main before these commits (16ac584): 0 violations. After them (43355d1): **2 runs fail**, with no displacement,
pace, leader or enemy violations:
- Hastings seed 2: one friend pair, Norman archers 1 / Norman infantry 1, onset 'march' at t = 21100 s with gap
  -0.1 m, then held at -0.2 m for 5,345 ticks while both are Moving (never below 90% of the footprints). The
  16ac584 code with the new Hastings scenario gives the same count, so it is the layout meeting the movement code:
  `collide_len` keeps a pair at the gap it already has (floor = min(g0, 0)), so a 0.1-0.2 m overlap made by a turn
  or reshape is never separated.
- Waterloo seed 2: 1 tick (onset 'march'). On cfec13b the new Waterloo layout also gave onsets 'form' (a square
  forming beside a line, Hanoverian Grubenhagen and the 2nd Light KGL: the smaller, correct square forms where the
  old one was refused) and 'rally'.
Handed to the movement work: a small overlap should be separated, not held.

## Open items

- Polybius 18.30.8 also puts 3 ft between ranks: `manipular` rank_d stays 1.2 m.
- Pompey's depth at Pharsalus (Frontinus' ten deep does not fit the frame at 1.8 m a file).
- Whether Polybius' reason for the open file (18.30.7) applies to the Iberians and the Libyans in Roman arms
  (`sword_order` keeps them at 1.0 m).
- Roman quality: the consistent fix waits for the phalanx-disorder mechanism at Pydna.
- combat.rs:338 (fire control) still tests `file_w < 1.5`; equivalent to `formed_order()` for every formation that
  fires ballistic weapons.
