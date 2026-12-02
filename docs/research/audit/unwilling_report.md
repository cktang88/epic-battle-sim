# Unwilling troops: the will to close (`unwilling_k`)

Scope: one general engine mechanism (combat.rs `resolve_charges`, tactics.rs stall release, tuning.rs switch).
No scenario data changed, no battle names in code. Adopted (default 1) after the gate below.

## 1. The problem

`motivation` (-1..1, per group or inherited from the command) moved only starting morale (world.rs), the rout
threshold and recovery (morale.rs) and surrender resolve. Nothing made men who did not want the fight behave
differently while closing. At Leuctra the Peloponnesian allies (motivation -0.5; circ_leuctra_report.md item 4)
were ordered forward (scripted, Diod. 15.55.3 [S]) and, at 48 seeds, met the refused Boeotian wing in 60% of runs,
although the sources have the two never meet (Diod. 15.55.2; Xen. Hell. 6.4.14-15).

## 2. Sources

[V] = read in this pass (Perseus, Godley's Herodotus and Crawley's Thucydides); [S] = secondary or cited without
re-reading.

| Source | What it says | Used for |
|---|---|---|
| Hdt. 9.67 [V] | Plataea: "All the rest of the Greeks who were on the king's side fought badly on purpose, but not so the Boeotians"; the multitude of the allies "had fought no fight to the end nor achieved any feat of arms" | the core: unwilling contingents do not press their attack home |
| Hdt. 8.85.1 [V] | Salamis: of the Ionians "a few of them fought badly according to Themistocles' instructions, but the majority did not" | shirking is partial, a share of the body (w is a share, not all or nothing) |
| Hdt. 7.223.3 [V] | Thermopylae, last day: "the leaders of the companies beat everyone with whips from behind, urging them ever forward" | men without will to go forward have to be driven; the will to close is not given by the order |
| Hdt. 7.233.1 [V] | the Thebans "fought against the king's army as long as they were with the Hellenes and under compulsion. When, however, they saw the Persian side prevailing ... they split off" | they fought when attacked, and changed course when one side visibly prevailed: the will applies against an enemy that stands firm |
| Xen. Hell. 6.4.15 [V, circ_leuctra] | the allies "one and all without heart for fighting, while some of them were not even displeased" | Leuctra input (motivation -0.5) |
| Paus. 9.13.9 [V, circ_leuctra] | "reluctance to stand their ground, and ... giving way wherever the enemy attacked them" | as above |
| Thuc. 5.72.4 [V] | Mantinea: the older Argives, Cleonaeans and Orneans "the greater number not even waiting to strike a blow, but giving way the moment that they came on" | context only. This is defenders breaking before contact, which the existing `break_before` already models |
| du Picq, *Battle Studies* [S] | the effect of a charge is moral; the contest of nerve before contact | already the basis of `resolve_charges` (code comment) |

Project Gutenberg (du Picq) and LacusCurtius Caesar *BG* 1 (Dumnorix's Aeduan horse began the flight, 1.18.10)
could not be fetched in this pass, so they are not cited as [V].

## 3. Mechanism

The **will to close** of body i against body t is

    w = 1 + unwilling_k * min(motivation_i, 0), clamped to [0, 1],   if t is Steady
    w = 1,                                                        if t is not Steady (Hdt. 7.233)

Read w as the share of the body that wants to close. The share 1 - w "fights badly on purpose" (Hdt. 9.67), and
Hdt. 8.85 makes that a share of a body, not all or nothing. Three uses, all in existing tests:

1. **Foot charge test** (`resolve_charges`, du Picq's contest of nerve). The absent share halts short:
   `p_falter' = 1 - (1 - p_falter) * w`. A charge that is not pressed does not break the enemy either:
   `p_break' = p_break * w`.
2. **Horse charge test.** The absent share of the riders turns off: `p_ref' = 1 - (1 - p_ref) * w` (the
   existing refusal, horses swirl and fall back).
3. **The check stands.** A body with w < 1 that has faltered short of an enemy does not take the charge up again
   at it while that enemy is Steady and active, for the face-off window that `falter_once_k` already uses
   (30 min, the `charge_fails` memory). Before, a stalled body was released at 0.02/s whenever it was Steady, so
   it re-rolled the test about once a minute and reluctance only delayed contact. Once the enemy is shaken, the
   normal release applies (Hdt. 7.233).

Willing bodies (motivation >= 0) take exactly the old path: same arithmetic, same random draws. Battles without a
negative-motivation body are byte-identical (checked on Cannae: identical eval output). Defence is untouched: an
unwilling body that is attacked fights back (Hdt. 7.233, "fought ... under compulsion").

No new constant. The only number is the existing motivation input, read as a share (unwilling_k = 1 is the
identity scale).

## 4. Bodies with negative motivation, and how they changed

Event counts are over seeds 1-4, from `battlesim run --events` (Austerlitz seeds 1-2): the body's own charges
that faltered, its impacts (charges that went home), its horses' refusals, and enemies that broke before its
charge.

| Battle | Bodies (motivation) | Before (k=0) | After (k=1) |
|---|---|---|---|
| Leuctra | Peloponnesian allied hoplites x7, 1,000 each (-0.5, `sourced`); Lacedaemonian horse x2 (-0.2) | falters 11, impacts 6, broke-before 2 | falters 2, impacts 0, horse refusals 3. The first falter stands, so it is not re-rolled until contact |
| Thermopylae | Theban hoplites 400 (-0.5, command) | falters 3, impacts 6 | falters 7, impacts 1. `thebans_captured` 75 -> 100%, `th_d2_thebans` 0.28 -> 0.40 |
| Zama | Ligurians & Celts W/E x24 (-0.2); Balearic slingers x6 (-0.1) | falters 204, impacts 143 | falters 87, impacts 57 (fewer re-rolls). `mercs_break` median 73 -> 65 min, still 100% |
| Austerlitz | Kienmayer's cavalry x5 and infantry x4, Kollowrath's IR x12, Liechtenstein's cuirassiers and dragoons x5 (all -0.2) | falters 96, impacts 103 | falters 48, impacts 63 |
| Agincourt | French rearguard foot x4 (-0.1) | rearguard never charges | identical |

The negative values for Zama and Austerlitz are design values (conduct/zama.md 2: "design ... motivation -0.2";
Austerlitz similar). Now that motivation acts on behaviour, they deserve a source check. Polybius 15.13.1 has the
mercenaries at Zama prevail at first "by their courage and skill" [S], which does not read as unwilling. This is
flagged for the Zama scenario owner and not changed here.

## 5. Gate

**A/B, battle fidelity (the eval's aspect-weighted closeness), seeds 1-4.** The pod was unreachable (web terminal
404), so the A/B ran locally on the five battles that can change. The other ten are byte-identical by construction.

| Battle | k=0 | k=1 | delta |
|---|---|---|---|
| Leuctra | 60.8 | 66.8 | +6.0 |
| Thermopylae | 77.9 | 78.2 | +0.3 |
| Zama | 78.2 | 78.1 | -0.1 |
| Austerlitz | 75.7 | 75.2 | -0.5 |
| Agincourt | 86.1 (8 seeds) | 86.1 | 0 |
| other 10 | | | 0 (identical) |
| **sum** | | | **+5.7** (threshold +-40: not WORSE) |

At 8 seeds: Thermopylae 78.2 -> 76.6 (Greek wins 1 -> 0), Zama 78.4 -> 77.6, Agincourt 86.1 -> 86.1. Both are within
single-battle noise.

**Leuctra in detail (the motivating case).**

| | k=0 | k=1 |
|---|---|---|
| 16 seeds: battle fidelity, wins B:S | 66.4, 7:9 | 67.4, 5:11 |
| 48 seeds: battle fidelity, wins B:S | 66.7, 19:29 | 66.8, 17:31 |
| `k_refused_wing` (allies never meet the refused wing), 48 seeds | 39.6% | **72.9%** |
| `allies_light` / `spartan_allies_dead`, 48 seeds | 66.7% | 72.9% |
| `spartan_right_routs`, 48 seeds | 29.2% | 35.4% |
| `spartan_army_breaks`, 48 seeds | 25.0% | 31.2% |
| `lc_d4_allies` (back at the camp), 48 seeds | 43.8% | 45.8% |

The win count moves within noise (17 vs 19 of 48). The remaining meetings are charges that went home on the roll:
with w = 0.5, about 0.44 of the first charges at a Steady body still go in, and seven bodies roll.

**Invariants.** `battlesim inv` with unwilling_k=1 on Leuctra, Zama, Thermopylae, Agincourt and Austerlitz, seeds 1-4:
every count is 0 (friend_ovl, friend_xcross, enemy_in, fug_in, cap_viol, disp_viol, leader_viol, initial_ovl,
friend_stuck). The other ten battles are byte-identical.

**Realism audit.** `realism_audit.py`, 300 s snapshots, seeds 1-4 (Austerlitz 1-2), means per run, k=0 -> k=1:

| Battle | overlap / xcross / enemy_in / teleport / drift_idle | face3 % | holes | idle_off |
|---|---|---|---|---|
| Leuctra | 0 -> 0 | 27.8 -> 24.4 | 0.02 -> 0.01 | 0.06 -> 0.03 |
| Zama | 0 -> 0 | 6.95 -> 6.25 | 1.25 -> 1.19 | 0.65 -> 1.33 |
| Thermopylae | 0 -> 0 | 10.7 -> 9.6 | 0.38 -> 0.41 | 0.10 -> 0.14 |
| Agincourt | identical | 7.4 -> 7.4 | 0.34 -> 0.34 | 0.02 -> 0.02 |
| Austerlitz | 0 -> 0 (rout_thru 0.01 -> 0, melee_far 0.01 -> 0) | 29.7 -> 29.2 | 1.45 -> 1.69 | 1.52 -> 1.55 |

`drift_idle` stays 0 and the hard counts stay 0. face3 is better everywhere. Zama's `idle_off` rises: faltered
bodies stand facing the enemy they halted short of, not the command's mean front. Austerlitz holes are at 2 seeds.
Judged no worse.

`cargo test --release -p battlesim`: all pass.

## 6. What remains

- **The march itself.** Unwilling bodies still march the whole way at the ordered pace and only hold back at the
  charge distance (25 m). No source found here gives a pace for a reluctant advance. A slower or halting approach
  would need its own sourced number.
- **"Unless their own wing is winning"** is read locally: the enemy in front is Steady or not. A wing- or
  army-level reading (Xen. 6.4.14: the left gave way when it saw the right pushed back) remains the scenario's
  scripted withdrawal trigger.
- **Pressed fighting.** Once in melee, an unwilling body fights at full rate. Hdt. 9.67's "fought badly on purpose"
  may also mean a lower melee rate or an earlier give-way. That is not modelled; only the rout threshold moves with
  motivation.
- **Design values.** The Zama and Austerlitz motivations (section 4) now matter for behaviour, and their sources
  should be checked by the scenario owners.
