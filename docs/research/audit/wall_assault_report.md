# Wall assault: horse fighting at a standing wall, and recovery in the line

Tag kw_. Follows circ_hastings_report.md (0ed4008): with the English flanks closed, Hastings is mostly a
stand-off. Seed 2 shows it worst: almost no English body is in hand contact from 11:45 to 18:15, English
fatigue falls to near zero, and the Norman knights lose about 150 men all day. Two general mechanisms were
asked for. Both are implemented behind switches. One is adopted. While measuring them I found that the main
cause of the stand-off is a third thing, not in the brief.

## 0. Root cause of the stand-off: a jam behind the archers (found, not fixed)

Snapshots of seeds 1-5 (11:45-18:15) were run without either switch. In them, 43-75% of the knights' steady
body-minutes are spent in `Charging` or `Moving` at zero speed. Seed 2: 5,221 of 8,994 minutes. The knights'
hand contact over the same window is 19-149 body-minutes.

Seed 2 at 12:30 shows why. The whole Norman army stands at y 660-700, about 170 m below the wall. In front are
the archers, `Firing` in a formed `archer_block` (81 m wide, 2 deep), each line turned up to 38 deg to square
to its target. The infantry and the knights are pressed against the archers' backs. `collide_len` stops them
there (debug probe: "Norman infantry 5 blocked by Norman archers 3, g0 = 0"). Counted over the afternoon of
seed 3, in 2 s ticks:

- infantry stopped by its own archers: 38,679 ticks;
- knights stopped by archers: 36,746 ticks;
- all other blockers together: about 1,500 ticks.

The sources have the opposite. The horse came up *through* the others: "subveniunt equites et qui posteriores
fuere fiunt primi" (WP II.17, those who were last became first).

This is a passage-of-lines problem in phys.rs `solid_for` / `collide_len`. That is the movement agent's area,
so it is not changed here.

I ran one local probe that is not committed: friends are not solid to an `archer_block`. It frees the jam, but
the Normans then break by 13:00 in seed 2. At 8 seeds, battle fidelity is 60.0 (base 64.5) and Norman wins
are 2 of 8. A real fix has to be a sourced passage of lines (the archers step back through the intervals, or
the horse passes through them), measured on its own.

**Until the jam is fixed, the two mechanisms below cannot do much at Hastings.** In seed 2, 17 of 20
refusals happened with the riders' own foot standing between them and the wall.

## 1. Horse that will not charge home: fighting at the wall at a walk (`wall_walk_k`, adopted)

### Sources

- **William of Poitiers, Gesta Guillelmi II.17** [V: Latin and translation, CfA Bellaria 34]:
  - "subveniunt equites ... pudet eminus pugnare, gladiis rem gerere audent" (ashamed to fight at a
    distance, they dared to fight it out with swords);
  - "sic aliquandiu summa vi certatur ab utrisque";
  - the English "fortissime itaque sustinent vel propellunt ausos in se districtum ensibus impetum facere"
    (they held up or drove off those who dared to attack them with drawn swords).
- **WP, the last phase** [V]: "fit deinde insoliti generis pugna; quam altera pars incursibus et diversis
  motibus agit; altera, velut humo affixa tolerat ... sagittant, feriunt, perfodiunt Normanni". Repeated
  sallies against a wall that stands.
- **Bayeux Tapestry** [S]: mounted knights at the halt against the shield wall, spears thrown and thrust
  overarm.
- **Bouvines 1214** (William the Breton, prose, deremilitari) [V, partial]: Renaud of Boulogne's double ring
  of foot sergeants, from which he sallied and returned. The text does not say how the knights fought the
  ring.
- **Courtrai 1302 and Falkirk 1298** [S]: knights came up against close foot they could not break into and
  fought there. Not verified here.

The engine already had the one-off `cav_strike` bout: 30-90 s of blows at the refusal, then the horse falls
back 300 m. WP describes the riders choosing to fight hand to hand for some time. The switch puts that through
the engine's own melee: `melee_power` with its horse terms, the bouts, the push, and the existing static-melee
recoil, which takes horse off formed foot unless it is getting the better of the fight.

### Mechanism

Switch: `wall_walk_k`, in combat.rs `resolve_charges` / `walk_up_ok`. It applies when all of these hold:

- the horses fail the existing `charge_refused` test;
- the riders are horse (not chariots, not facing elephants) and the target is foot;
- the battle is before firearms (Ancient or Medieval era, as `cav_era_k`);
- the foot's reach does not exceed the riders' by more than `reach_gap_m` (the `held_off` rule: a pike hedge
  holds riders off as it holds foot);
- the way to the wall is clear (`collide_len`).

When it applies:

- The refusal keeps its costs: cohesion -0.12, morale -0.04 (the horses still balked).
- The riders come on at a walk (movement pace 0) and take up the ordinary melee at contact, with no impact and
  no charge bonus.
- If they have not reached the wall within the squadron's swirl time (the refusal's own 30-90 s draw,
  cavalry_charges.md 6 [E]), they fall back as from a refusal, and the failure goes into the refuse memory.

No new constants.

### Results

**Local A/B, 15 battles x 4 seeds** (same binary, pod unreachable): real-battle sum -2.3 against a threshold
of ±40, so neutral. Only pre-firearm battles change:

| battle | change |
|---|---|
| Zama | +4.1 |
| Hastings | -2.9 |
| Hydaspes | -2.6 |
| Pharsalus | -1.5 |
| Cannae | +0.4 |
| Cynoscephalae | +0.3 |
| Gaugamela | -0.2 |
| Pydna | +0.1 |

The other seven battles are unchanged. No winner changes, except Hastings 2-2 -> 3-1 at 4 seeds.

**Hastings, 16 seeds:**

| | base | `wall_walk_k` |
|---|---|---|
| battle fidelity | 64.5 | 64.8 |
| Norman wins | 6 | 6 |
| `k_horse_wall` close | 0.86 | 0.95 |
| `k_long_assault` close | 0.18 | 0.24 |
| contact aspect | 65.7 | 67.9 |

After the rebase onto eba7846 the Hastings figures are identical.

**Invariants:** inv 0 on 15 battles x seeds 1-4, and again on the 12 pre-firearm battles x seeds 1-4 after
the rebase.

**Audit** (15 x 4, 300 s snapshots), base -> adopted:

| metric | base | adopted |
|---|---|---|
| face3 | 278.8 | 276.6 |
| holes | 20.2 | 19.6 |
| idle_off | 8.3 | 6.4 |
| drift_idle | 0.01 | 0.01 |
| overlap | 0 | 0 |
| rout_thru | 0.05 | 0.08 |

**Tests:** pass.

**Adopted** (default 1).

## 2. Recovery of the slow store in a line under attack (`halt_feed_k`, lands at 0)

### Source check

physio.rs recovers the slow store (glycogen) at a flat 5%/h at a halt, marked PROVISIONAL "food, water,
sitting down". Burke, van Loon & Hawley 2017 (J Appl Physiol 122:1055; author manuscript read, LJMU
repository) [V] give:

- **Fed rate.** The highest resynthesis rates, 5-10 mmol/kg ww/h, come "when large amounts of CHO are consumed
  soon after the completion of the exercise bout". The mean storage rate is 5-6 mmol/kg ww/h. The store is
  ~80-85 mmol/kg ww untrained and ~120 trained. So 5%/h is the fed rate.
- **Unfed rate.** "Even in the absence of post-exercise CHO intake, glycogen synthesis occurs at rates of
  1-2 mmol/kg ww/h through gluconeogenesis".

So the sources support a reduced rate, not zero, for men who cannot eat. A man standing in the wall under
assault does not eat. WP's "languent Angli" (the English grow weary) in the last phase is consistent with
that [V].

### Mechanism

Switch: `halt_feed_k`, in physio.rs `unfed`. The halt recovery is multiplied by 1.5/5.5 (midpoints, about
1.4%/h) when the body cannot stand down to eat:

- an enemy is within a bowshot (~300 m, Strategikon, Dennis 1984 note 3, already cited in fire_masking.md); or
- it is shot at this tick; or
- it is in hand contact this tick.

### Results

- **Seed 2, both switches on:** English fatigue stays at 0.17-0.18 through midday, against 0.06 by 12:00 at
  base.
- **Local A/B, 15 x 4:** -2.1, neutral. Every battle moves; the largest moves are Leuctra +9.2, Pydna -7.0 and
  Pharsalus -4.3.
- **Hastings, 16 seeds:** 64.5 -> 67.0, Norman wins 6 -> 7. With `wall_walk_k` also on: 67.1, Norman wins
  10.

### Not adopted

Invariants rise:

- with `halt_feed_k` alone: Cannae seed 2, friend_ovl 0 -> 102 (Velites 2, a loose body, ends up inside the
  Triarii and Principes, "by march" and "by none");
- with both switches: Cannae seed 3, friend_ovl 8 (Numidian horse 2, `cav_loose`, inside the Libyans,
  Iberians and Gauls by `give_way` at one tick, 08:00).

Each switch alone was 0 on that seed. These are the latent loose-body passage and `give_way` overlaps
(melee_rate_report.md saw the same class at Cannae s3), reached on a different trajectory. They belong to the
movement agent. Under the round-2 rules the rise blocks adoption, so `halt_feed_k` lands at 0. **Masked
mechanism:** it is sourced and neutral on the score. Re-gate it once the loose-body overlap is fixed.

## Per battle (4 seeds, base -> adopted `wall_walk_k`)

| battle | base | adopted | change | winners |
|---|---|---|---|---|
| Agincourt | 87.2 | 87.2 | +0.0 | en 4 |
| Austerlitz | 75.7 | 75.7 | +0.0 | fr 4 |
| Cannae | 70.1 | 70.5 | +0.4 | car 4 |
| Cowpens | 74.9 | 74.9 | +0.0 | us 4 |
| Cynoscephalae | 73.2 | 73.5 | +0.3 | rom 4 |
| Gaugamela | 82.7 | 82.5 | -0.2 | mac 4 |
| Hastings | 64.3 | 61.4 | -2.9 | en 2 / nm 2 -> en 3 / nm 1 (16 seeds: 64.5 -> 64.8, nm 6 -> 6) |
| Hydaspes | 75.5 | 72.9 | -2.6 | mac 4 |
| Leuctra | 60.8 | 60.8 | +0.0 | spartan 4 |
| Marathon | 79.0 | 79.0 | +0.0 | greek 4 |
| Pharsalus | 81.0 | 79.5 | -1.5 | cae 3 / pom 1 |
| Pydna | 84.9 | 85.0 | +0.1 | rom 4 |
| Thermopylae | 77.9 | 77.9 | +0.0 | persian 4 |
| Waterloo | 74.8 | 74.8 | +0.0 | al 4 |
| Zama | 78.2 | 82.3 | +4.1 | rom 4 |
| **sum** | | | **-2.3** | threshold ±40 |

## What remains

1. **The archers' jam (section 0)** is the main cause of the Hastings stand-off. It needs a sourced passage of
   lines for formed missile foot in front of an advancing friend (WP "qui posteriores fuere fiunt primi";
   Strategikon XII on light troops withdrawing through the heavy foot). This is movement/phys work.
2. **`halt_feed_k`** is masked by the latent loose-body overlaps at Cannae (seeds 2 and 3).
3. **Sleep debt** (William of Malmesbury: the English sleepless night) still has no state in the engine.
4. **The hand fight's length** ("aliquandiu") rests on the engine's static-melee recoil hazard (0.25 per 10 s,
   unsourced). It is worth sourcing.
