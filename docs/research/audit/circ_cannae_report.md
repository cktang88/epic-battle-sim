# Cannae: battle circumstances as sourced inputs

Battle: `scenarios/cannae.json`. Brief: `circ_brief.md`, encoding the circumstances the sources give as inputs
so that the outcome emerges from them. [V] marks a passage read this session and [S] one taken from a secondary
source or from memory.

## Circumstances found and how they are encoded

| # | Circumstance | Source | Encoded | Value and derivation |
|---|---|---|---|---|
| 1 | The Volturnus blew dust into the Romans' faces and took away their sight | Livy 22.43.10-11 (Hannibal camps with the wind at his back "which fills the arid plains with clouds of dust"), 22.46.9 (it "blew great clouds of dust into their faces, making it impossible for them to see in front of them") [V, Roberts, Wikisource]; Appian, Hann. 22 ("a strong and blinding wind rose carrying dust into the eyes of the Romans, which prevented them from seeing their enemies. The impetus of the Roman missiles was lessened ... not being able to see and avoid the enemy's weapons") and 23 [V, White, livius.org]; Plutarch, Fab. 16 [S] | **New engine mechanism `dust_k`** (below). Adopted, default 1 | See below |
| 2 | Where the wind came from | Pliny, NH 2.119: "ab oriente brumali vulturnus" [V, Latin, LacusCurtius] | `weather.wind_bearing` 315 -> **302** (toward) | The winter-solstice sunrise azimuth at 41.3 N: cos A = sin(-23.44)/cos(41.3) = -0.53, A = 122 deg. The wind blows from 122, toward 302. In Polybius' frame (Romans facing south, 3.113.2 and 3.114.8) it meets the Roman front 58 deg off square, so the cosine is 0.53, and it is behind the Carthaginians. Livy's frame has the Romans facing north (22.46.8) and is not used |
| 3 | How strong the wind was | Appian 20 ("a stormy east wind"), 22 ("a strong and blinding wind") [V]; Beaufort scale [V] | `wind_speed` 5 (unsourced) -> **10.8 m/s** at full | Beaufort force 6, "strong breeze", lower bound |
| 4 | When it rose | Appian 20: Hannibal "protracted the time till about the second hour so that the wind might come to his aid"; 22: when the battle was joined, the wind rose [V] | **New `weather.wind_t`** time series (general, like `rain`): `[[0,2],[0.167,2],[1.333,10.8],[7,10.8]]` | The engine default of 2 m/s holds until the second hour begins. Hours are 70 min, counted from the 05:30 sunrise, so the second hour runs 06:40-07:50. The wind rises linearly over that hour to 10.8 m/s |
| 5 | Ground dry | Livy 22.43.10 "campis torridis siccitate" [S, Latin; the English read: "arid plains"] | `ground_wet` 0 (already set) | Dust needs dry ground: dust x (1 - wetness) |
| 6 | Sun | Polybius 3.114.8: neither side was inconvenienced by the rising sun [V]; Livy 22.46.8 "obliquely" [V] | Nothing to encode | The engine has no sun-glare term, and the sources say there was no glare |
| 7 | Celts fought naked | Polybius 3.114.4 "the Gauls naked" [V]; Livy 22.46.6 naked above the navel [S] | Scenario `library` type `gallic_warrior_naked`, used by all 36 Gallic companies | Body protection is the library's unarmoured man (balearic_slinger: melee 0.05, missile 0.05) instead of 0.25/0.25. Shield 0.18, weapons and everything else are unchanged |
| 8 | Iberians in linen tunics | Polybius 3.114.4 "short tunics bordered with purple" [V]; Livy 22.46.6 linen tunics [S] | `iberian_scutarius_tunic` for all 20 Iberian companies | Body protection 0.05/0.05 instead of 0.35/0.40 (no body armour is named). The scutum (0.22) is kept |
| 9 | Half the legions newly raised | Polybius 3.107.9-10 (eight legions "a thing which had never been done before") [V]; Livy 22.36.2-4 (four new legions enrolled, 10,000 recruits) [V]; Polybius 3.106.5, 3.108 (earlier defeats put down to "newly raised and quite untrained levies") [V] | `experience` on the hastati and principes bodies of all three legion commands 0.45 -> **0.23** | The sources do not record which legions stood where, so every body takes the mean: (4 x 0 for raw recruits, the scale's floor, + 4 x 0.45, the scenario's value for the legions in the field since 217) / 8. The triarii, the oldest men (Polybius 6.21.7-9), keep 0.5 |
| 10 | Deep, narrow maniples | Polybius 3.113.3 [V] | Already encoded: 32 ranks, intervals almost closed | No change |
| 11 | Hannibal's veterans | Libyans and Iberians, veterans since Spain, Trebia and Trasimene | Already encoded: Libyans experience 0.85, Iberians 0.8 | No change. The Gauls' `sourced` values (0.6/0.45/0.5/0.05) are already applied (`sourced_k` 1) |
| 12 | Crowding of the Roman mass | Polybius 3.115-116 [V] | Already modelled by `press_k` and `support_push_k` | No change |

### The `dust_k` mechanism (engine, general, no battle names)

- **Dust lifted.** `Env::dust_lift() = clamp((U - 5.5) / (10.8 - 5.5), 0, 1) x (1 - ground wetness)`. Here U is the
  current wind speed, 5.5 m/s is Beaufort force 4 ("raises dust and loose paper", [V]) and 10.8 m/s is force 6,
  the "strong" wind Appian calls blinding.
- **Dust in a body's face.** `dust = dust_k x lift x max(0, cos(the angle between the wind and the body's
  facing))`. There is none with the wind abeam or behind.
- **Sight.** `1 / (1 + smoke_k x dust)`. This reuses the conversion the engine already applies to dense powder
  smoke ("could not see their enemies").
- **What the sight factor scales:**
  - the shooter's aim (`compute_fire`'s visibility term). Appian 22: "the impetus of the Roman missiles was
    lessened";
  - the shield's warding share in `protection()`, against both blows and missiles. Appian 22: "not being able
    to see and avoid the enemy's weapons".
- **Wind data.** `weather.wind_t` gives the wind speed over time. `Env.wind_speed` holds the current value, and
  physio's wind cooling now reads it. It is identical when `wind_t` is empty.
- **Where it acts.** Every other battle has wind of 3 m/s or less, below force 4, so the mechanism is a no-op
  there. A run of seed 1 of each of the other 14 battles gives byte-identical output with `dust_k` 0 and 1.

## Results (local, Cannae; other battles byte-identical)

| | battle fidelity, 16 seeds | Carthaginian wins | Roman army breaks (median) | Carthaginian losses (median) | Roman losses (median) |
|---|---|---|---|---|---|
| before (main) | 69.6 | 16/16 | 08:02 | 2.7% | 82% |
| after (all data, `dust_k` 1) | 69.2 | 16/16 | 08:01 | 2.5% | 73% |
| after, data only (`dust_k` 0) | 69.1 | 16/16 | 08:03 | 2.2% | — |

- **Contact checkpoints.** The worst checkpoints do not change: `k_hasdrubal_rear` 0.07 -> 0.06,
  `k_libyan_e_flank` 0.16 -> 0.13, `k_libyan_w_flank` 0.19 -> 0.18 and `k_inf_first` 0.63 -> 0.55. The
  differences are noise.
- **Single changes at 8 seeds** (base 69.0):
  - wind data alone: 69.0;
  - with dust: 67.5;
  - with naked Celts: 67.3;
  - with raw legions: 68.0.
- **Gate.** None is WORSE: the threshold at 16 seeds is 20 summed. The engine A/B is Cannae only (-0.4), and
  the other 14 battles are byte-identical.
- **Invariants.** `battlesim inv` on Cannae seeds 1-4 is 0 on every count. The other battles are byte-identical,
  so their counts are unchanged.
- **Realism audit** (Cannae, seeds 1-4, means before -> after):
  - `idle_off` 1.03 -> 0.16;
  - `drift` 0.17 -> 0.12;
  - `face3_pct` 7.65 -> 7.43;
  - holes 1.09 -> 1.69 (the per-seed spread is 0.66-2.2);
  - no overlaps, teleports or rout-through.

## Why the circumstances do not move the score (traced)

The Roman maniples rout after about 6 minutes of melee at p50 1.2% losses. The Roman morale drain before the
routs is contagion 42%, army 30% and fatigue 17%. Losses are only 6% of it (seed 2). Two further traces
explain the rest:

- Seed 1, Hastati L 13, the end body of the left legions, is deployed straight in front of Libyans E. Its
  cohesion falls from 0.92 to 0.45 in 5 minutes once Libyans E 6 strike its flank at 07:24. It breaks at
  07:30 with 9% loss.
- The Libyans are on the Roman flanks by 07:03-07:30 because the Roman wing maniples stand straight in front
  of the Libyan blocks (compensation_report.md, Cannae row).

The cause is the push and contagion collapse that the compensation report traced, together with the deployment
geometry. Neither is a missing circumstance. With the Romans breaking within the first hour, the Celts' and
Iberians' nakedness cannot show: the Carthaginian centre is never in a long frontal fight, and its losses stay
near 2.5% (Polybius 3.117: 4,000 Celts and 1,500 Iberians and Africans dead). The dust works in the
Carthaginians' favour, as the sources say it did. It costs about 1 point on its own, which is within the noise.

## Still missing

- **The push and contagion collapse of the Roman maniples.** This is the melee owner's area. It is the single
  cause of the early Roman break and of the Carthaginian losses of 3%.
- **The Roman wing maniples stand in front of the Libyan blocks.** Deployment geometry: the flank contact comes
  at 07:03 instead of 08:15.
- **Dust and command.** Appian 23: the dust "prevented them from even guessing what was taking place". It is not
  applied to command, perception or leader aura, because dust in the face does not limit visibility range in
  the engine's sense.
- **The wind's ballistic effect on missiles.** The tail wind adding range and weight to the Carthaginian
  missiles (Appian 22) is not modelled. Only the shooter's sight is.
- **The Roman oath.** Livy 22.38.2-5: the men swore not to leave the ranks for flight or fear, for the first time.
  It is a discipline or motivation input with no source for a magnitude, and is not encoded.
- **Livy's frame.** Livy has the Romans facing north (22.46.8) and Polybius has them facing south. The wind's
  angle to the Roman front depends on which is right. Polybius' frame is used.

## Deep phase-by-phase match (dh_, 2026-12-02)

Base: origin/main 746cd04. 16 seeds: fidelity 75.1, Carthage 16 of 16. Sources: Polybius 3.113-3.116 (Paton,
LacusCurtius) [V] and Livy 22.46-47 (Latin, The Latin Library) [V], both re-read this session.

| P | time (sim keyframes) | history | sim (seed 1 trace, 16-seed medians) | match |
|---|---|---|---|---|
| P1 | 06:30 | The light troops engage first (Pol. 3.115.1) | velites and slingers skirmish; k_light_first 0.67 | yes |
| P2 | 06:45-07:30 | Hasdrubal's horse and the Roman horse fight front to front by the river, dismount, and the Romans are driven along the river (Pol. 3.115.2-4; Livy 22.47.1-3) | the Roman horse is broken by about 06:56 (d0700_rom_cav_r 0.06: only fugitives at 07:00) | early |
| P3 | ~07:30-08:15 | The crescent stands for a short time, then gives way; the Romans, crowded in from the wings, follow it into the centre "ad subsidia Afrorum ... qui utrimque reductis alis constiterant" (Livy 22.47.7). Polybius 3.115.7: centres and wings did not engage together, the crescent being "a long way in advance of its wings" | **the Libyans E wheel order fires at 06:57 in all 8 traced seeds** (W at 07:10-07:30). The Roman allied horse, fighting the Numidians, comes within the trigger's 250 m of Libyans E (06:55 Allied horse 2 charges Libyans E 5). Libyans E then march 200 m out in front of the crescent and meet Roman maniples head on (07:20, y 1910) | **first divergence** |
| P4 | 08:15 | The Libyans face inward and charge both Roman flanks (Pol. 3.115.9-11) | the Roman maniples rout at low loss before the crescent yields (contagion; compensation_report.md), so there is no pocket; k_libyan_w/e_flank 0.21/0.36 | diverged |
| P5 | 08:30+ | Hasdrubal charges the legions in the rear in several places (Pol. 3.116.7-8) | k_hasdrubal_rear 0.06 | diverged |
| P6 | to ~14:00 | The encircled mass is cut down; Carthaginian loss 5,700-8,000 | Roman break 08:19 median; Carthaginian loss p50 8.4% (killed 3.7%) against 11.6-16.2% | short fight |

### Deployment geometry: tested, not landed

The Roman foot stands at x 1985-3185 (1,200 m: 32 ranks at Polybius' 1.8 m file, Goldsworthy's 1,050-1,500 m).
The Carthaginian infantry runs from 1939 to 3230, so the two end Roman bodies (about 85 m on each side) are before
the Libyan blocks. Livy 22.47.7 and Polybius 3.115.8 have the Romans reach the Africans only after pushing into
the centre. Variant C1 narrowed the Roman foot to the gap between the Libyan blocks: every Roman foot and velite x
was scaled about the centre (2585) by 25.5/30, giving 1,012 m. That is 37 ranks, which keeps the 1.8 m file
(18.30.6-9) and makes each maniple of about 150 men ~4 files by 37 ranks, "many times" deeper than its front
(3.113.3). The lines were re-spaced 71 m to take the extra depth.

| | 8 seeds | 16 seeds | k_inf_first | k_libyan_w / e_flank | d0630_rom_inf_r/c/l | d0730_rom_inf_r/l | lib_e_contact |
|---|---|---|---|---|---|---|---|
| base | 74.5 | 75.1 | 0.60 | 0.21 / 0.36 | 0.87 / 0.90 / 0.87 | 0.34 / 0.32 | 06:56 |
| C1 | 74.9 | 74.8 | 0.71 | 0.19 / 0.31 | 0.77 / 0.75 / 0.77 | 0.15 / 0.15 | 06:57 |

The change is neutral. The Libyan timing does not move, because the geometry is not what sets it off (P3 above).
It also puts the front 38 m below the band of the scenario's own keyframe. Not landed.

Trigger test (data): the Libyans wheel on `zone_held pocket` only, without the `enemy_near` alternative. 8 seeds
73.8 (C1 geometry 73.9). The Libyans never wheel (k_libyan flanks "no contact"), because the Romans never take
the pocket. Carthaginian loss rises from 3.7% to 7.0%, which is closer to the band, but only because the crescent
now fights alone. Not landed.

### What is open (dependencies)

- **P3 trigger.** `enemy_near` counts any enemy body, so the allied horse sets off the Libyan wheel. The sourced
  condition is Roman foot on the Libyans' flank. This needs an optional kind filter on `enemy_near`, which is
  the scenario-triggers owner's area.
- **P4.** The Roman cohesion collapse at low loss belongs to the cohesion owner. Until the maniples hold for
  the hour the sources give, the crescent never yields, the pocket never forms, and neither the Libyans nor
  Hasdrubal can strike where history has them.
- The loose-body overlap (seeds 2-3, `halt_feed_k`) belongs to the passage-of-lines owner. Not touched.

### P3 trigger: an arm filter on `enemy_near` (dh_, landed)

Engine schema: `enemy_near` takes an optional `kind`: "foot", "horse", "chariot", "elephant" or "artillery"
(artillery also counts engines). With it, only enemy bodies of that arm count. Without it, every fighting body
counts, as before. An unknown arm is rejected when the scenario loads. This is a scenario feature, not a tuning
switch, so no existing trigger changes: the other 14 battles give identical seed 1 results with and without the
code.

Cannae data: both Libyan `sourced_when` alternatives now read `enemy_near {command: car_lib_*, gap: 200, kind:
foot}`. The condition is still the sources' own: the legions, following the Celts in, "had the Libyans on both
flanks" (Polybius 3.115.8 [V]), "ad subsidia Afrorum peruenerunt" (Livy 22.47.7 [V]). The scenario's 250 m / 200 m
reading of that is unchanged.

| main b721fd9, 16 seeds | fidelity | winners | Carthaginian loss p50 | car_losses | k_libyan_w / e_flank | Libyan wheel fires |
|---|---|---|---|---|---|---|
| any arm (old) | 74.1 | car 15, rom 1 | 8.7% | 0.50 | 0.43 / 0.17 | E 06:57 (allied horse), W 07:10-07:30 |
| foot only | **75.7** | car 16 | 10.1% | 0.56 | 0.37 / 0.25 | 07:03-07:17 (Roman end maniples) |

Invariants: 0 on Cannae seeds 1-4.

The wheel now waits for foot. It still comes early, because the end maniples of the Roman line stand in front
of the Libyan blocks and close to within 200 m as the line advances. That is the deployment-geometry item above:
narrowing the Roman front was neutral, and P4 is blocked on the cohesion owner.

### Related trigger work: `fought` (Pydna, dh_)

There is a new scenario condition, `fought {command}`. It is true once any body of the command has been in hand
contact, and it stays true. It is for sources whose trigger is that a fight began, not that it is going on now. Pydna
uses it for the phalanx's advance (Plutarch Aem. 18.1-2 [V]: the loose horse "brought on a battle", reinforcements
were sent to either side and "the engagement became general"; Livy 44.40.9 [V]: of the Thracian guard "pauci
primo ... dein plures, postremo omnes" crossed). The old condition, `engaged rom_guard` at or after 15:20, waited
for a melee in progress, and after the cohesion fix the Thracian skirmishers evaded until 15:56. 16 seeds on main:
83.6 -> 87.2, Rome 16 of 16, pd1550_mac_pr/pc/pl 0.77/0.76/0.76 -> 0.96/0.95/0.93, k_phalanx_pael 0.85 -> 1.00;
inv 0 on seeds 1-4. No other scenario uses the condition.

## P2: the horse fight by the river (`wheel_room_k`; Roman horse 8 deep)

**Why it ended in a minute.** `cav_decide_k` settles any horse-against-horse melee at a rate of 1/60 s: the side
with less pressure turns and flies. The Roman equites (2,400) against Hasdrubal's Spanish and Gallic horse (6,000)
always lose that test: seed 1, contact 06:54, all five bodies give way 06:54-06:59 with 3-12 men lost of 480 each.
Polybius says this fight was the exception to the quick decision: "there were none of the normal wheeling
evolutions, but having once met they dismounted and fought man to man" (3.115.2-3 [V]); Livy 22.47.3 [V, Latin]:
"frontibus enim aduersis concurrendum erat, quia nullo circa ad euagandum relicto spatio hinc amnis, hinc peditum
acies claudebant".

**Geometry.** The horse wings stand in line with their foot (Roman equites y 1390, hastati 1370; Carthaginian horse
2100, Iberians 2000-2120), as Polybius 3.113 has them. They meet about 350 m ahead of the legions because the Roman
horse rides out 470 m to the Carthaginians' 190 m. Livy 22.47.1-4 has the order: the light troops first, then the
horse, and the foot fight "sub equestris finem certaminis" (toward the end of the horse fight), so the horse meeting
ahead of the foot lines is the sources' order. What confines the horse is beside it, not the foot behind: the river
and the squadrons abreast.

**The room to wheel, sourced.** "Between each troop there must be a space equal in length to the front of a troop,
so that there may be no difficulty in wheeling and facing round" (Polybius 12.18.3, Paton [V]). `wheel_room`: a horse
body has room when, on at least one flank, the free ground beside it (to ground horse cannot cross, or to any formed
body beside it, overlapping its depth) is as wide as its own front. With `wheel_room_k`, a body that would give way
under cav_decide but has no room does not turn; the fight is fought out by the drain.

**Roman horse depth.** The equites stood 18 deep (unsourced): 27 m fronts with 36 m intervals, so by Polybius' rule
they had room. Polybius 12.18.3: "to be really useful cavalry should not be drawn up more than eight deep"; the turma
of 30 under three decurions (6.25.1-2). At 8 deep the 2,400 fill the 315 m between the Aufidus and the legions'
right with ~3 m intervals: no room to wheel, as the sources say. The Carthaginian horse (6,000 in two lines of six,
28 m fronts, 18 m intervals) also has none.

Results, Cannae 16 seeds on the pod (without support_push_k):

| | fidelity | d0700_rom_cav_r | k_cav_river_fight | k_hasdrubal_allied | k_hasdrubal_rear | Roman break | Carth. loss p50 |
|---|---|---|---|---|---|---|---|
| main (dca_base) | 63.6 | 0.06 | 0.69 | 0.23 | 0.12 | 07950 s | 9.5% |
| 8 deep, switch off | 64.7 | 0.06 | 0.71 | 0.31 | 0.13 | 08520 s | 9.0% |
| 8 deep, `wheel_room_k` 1 | 66.8 | 0.91 | 0.96 | 0.46 | 0.18 | 08220 s | 7.7% |

Seed 1: no quick decision on the river flank; the equites hold to 07:08-07:12 and then lose by the drain (2.5 to 1).
The horse fight now stands at 07:00 as the keyframe has it. Hasdrubal's rear charge stays early (z 2.5): the
following steps fire off the rout triggers.

Gate (`wheel_room_k`, both arms with the 8-deep data): pod A/B 4 seeds -2.2, 8 -0.7, 16 -1.1, 24 **+0.1** (thr 16):
Cannae +2.4, Austerlitz +0.8, Cowpens +0.6; Pharsalus -2.7, Hydaspes -0.8. inv 15 x 1-4: 0. Audit 15 x 4: drift_idle
0.01 -> 0.03, overlap 0, rout_thru 0.01 -> 0.03, holes 20.3 -> 19.4, idle_off 7.9 -> 7.2. Adopted (default 1).
