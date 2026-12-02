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
