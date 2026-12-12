# Silence is not an order: audit of scenario holds and of the checks that score them (W18)

Principle (WORKFLOW.md, the user 2026-12-11): an account that does not mention a unit closing or fighting does
not mean it stood still. Scenarios hold a unit only where a source says so; eval scores attested outcomes only.

Setup: main at aa0982b; the baseline smoke is 15 battles at 2 seeds with `BSIM_EVAL_INV=1` (mean 76.2, inv 0). Idle
counters are from the eval text report (`IDLE body-min`) and seed-1 runs. The obj_done_k "hold taken ground"
rule is W17's and was left alone.

## Part A: scenario orders

### Where the idle time sits (baseline, body-min, mean of 2 seeds)

| battle | reserve | trigger_never | what it is | attested? |
|---|---|---|---|---|
| Pydna | 18.7k | 0.9k | `rom_main`/`rom_nasica` stand before the camp until the phalanx comes on (15:40); `mac_cav` never leaves (leave_field on leader_lost never fires) | **yes**: the phalanx struck the Roman line 'two furlongs from the Roman camp' (Plut. Aem. 18.9; Livy 44.40.6 [V]; checkpoint pd1550_*). Perseus' horse never closed (Livy 44.42.2 [V]; k_cav_never); the leader_lost trigger is the scenario's own design (grading/pydna.md section leaders). `rom_cav` (left) waited for the phalanx's rout: **silent, changed** |
| Zama | 13.8k | 0 | principes and triarii stand behind the hastati 07:13-09:29 until the second line routs | **yes**: Polybius 15.14.3-4 [V], Livy 30.34.11 [V] (Scipio brings them up to the wings only after the first two lines are beaten; checkpoints zd0830_*, k_vets_clash). Polybius 15.13.8 is read either way, as the principes standing firm or as them coming up in support, so this is the one attested hold with a disputed reading. Kept |
| Waterloo | 29.5k | 0 | Prussian arrivals and Allied reserves behind the ridge | arrivals are timed by sources (cps prussians_arrive, k_bulow_lobau); reserves held by Wellington's orders ([S]). Not changed |
| Hastings | 2.8k | 0.4k | knights waiting for the foot to engage; archers between 09:00 and 15:30 | **yes**: foot first, horse last (William of Poitiers II [V]; k_foot_wall, k_horse_wall). The citation is now on the order |
| Agincourt | 0.5k | 0.7k | rearguard (Marle/Fauquembergues; the rest; the mounted rearguard) whose trigger (main 50% routed) does not fire in 65 min | **yes**: Monstrelet [V]: the rear charged / fled only after the van and main battle were beaten (k_rear_charge, k_rear_fled) |
| Leuctra | 0.1k | 0.7k | Boeotian refused wing never ordered in | **yes**: ordered to avoid battle (Diod. 15.55.2 [V]; k_refused_wing, k_refused_column) |
| Pharsalus | 2.6k | 1.3k | the Pompeian lines stand to receive; Caesar's third line | **yes**: Pompey ordered his men to stand (BC 3.92 [V]); the third line 'had not been engaged' (BC 3.94.1 [V]; k_third_held). All scripted orders fire (seed 1) |
| Cowpens | 0.1k | 0.2k | Continentals' 'withdraw' (refused flank) trigger at 90 m does not fire in some runs | **yes**: the misunderstood order is attested (NPS [V]; k_71st_right). The trigger is a distance, not a hold on contact |

### Every order with a `when` or a standing hold

The full list (195 entries: battle, script index, command, kind, trigger, whether the note cites a source) is in the appendix
at the end. 83 entries cite no source in the order's own note. I checked each of those against the checkpoint or command note
that describes the same event:

- **Sequence attested elsewhere in the same scenario** (citation now added to the order where marked +):
  Hastings knights after the foot (+, WP [V]); Agincourt main follows the van (+, Monstrelet [V]); Marathon dromos
  at bowshot (+, Hdt 6.112); Cynoscephalae Roman right and elephants after the left gives way (+, Polybius
  18.23.8, 18.25 [V]); Zama principes/triarii (+, Polybius 15.14.3-4); Gaugamela chariots, Mazaeus, Simmias'
  halt, the phalanx right following the wedge, the Indian raid, the rear reserve at the baggage (Arrian
  3.13-3.14 [V], checkpoints k_chariots, k_mazaeus_first, gap, k_second_baggage); Hydaspes Porus' line and
  Alexander re-forming (Arrian 5.15-5.16 [V], k_phalanx_waits); Cannae Hasdrubal's ride (Polybius 3.116.6-8
  [V]); Pharsalus second lines closing up (BC 3.93 [V]); Cowpens Washington and Howard (NPS [V]); Thermopylae
  third wave (Hdt 7.223 [V]); Waterloo Union/Household charge, the Guard repulse, general advance ([S],
  k_heavies, k_guard_attack); Austerlitz Friant/Gudin (historyofwar [S], k_friant), the Allied turn back to the Pratzen
  (k_pratzeberg), the Guard horse (k_rapp).
- **Reactive triggers that are doctrine, not holds:** Austerlitz Nansouty/d'Hautpoul/Kellermann/Liechtenstein
  (charge when hostile horse comes within 500-600 m; the note already says no source gives the hour); Pydna
  Thracians sallying when the guard comes near; Zama velites withdrawing when the elephants close. These
  trigger action on proximity and never keep a body from a fight that comes to it.
- **Silent, changed:** Pydna `rom_cav` (Roman horse, left). It was held until half the phalanx had routed.
  No source holds it: Plutarch and Livy say nothing of the Roman horse until the pursuit. It now goes in when
  the engagement becomes general (Plut. Aem. 18.1-2 [V]: 'reinforcements were sent to either party'). That is the
  same event that already releases the Macedonian light troops.
- **Attested non-engagement, trigger by design, kept:** Pydna `mac_cav` leave_field on leader_lost; Agincourt
  rearguard; Leuctra refused wing.

## Part B: scoring

I audited all 32 `contact` checks, 122 `engagement` checks and 255 `disposition` checks. The engagement checks most likely to
penalise silence are those that punish contact: `contact never`, `not_engaged`, and an early `first_contact`. Every
`not_engaged` and `never` check cites a positive statement that the body did not fight:

| check | battle | source |
|---|---|---|
| cav_no_line, k_cav_no_archers | Agincourt | Monstrelet [V], Gesta [S] |
| k_rear_fled | Agincourt | Monstrelet [V] |
| k_col4_surprised | Austerlitz | historyofwar, Wikipedia [S] |
| k_legion_refused | Cowpens | Tarleton's account [D] |
| k_rright_waits | Cynoscephalae | Polybius 18.23.8 [V] |
| k_second_reserve | Gaugamela | Arrian 3.11.8-3.12.1 [V] |
| k_phalanx_waits, k_craterus_late | Hydaspes | Arrian 5.16.1-3, 5.12.1 [V/F] |
| k_refused_wing, k_refused_column, k_no_camp_fight | Leuctra | Diod. 15.55.2, Xen. 6.4.12-15 [V] |
| k_wings_let_go | Marathon | Hdt 6.113 [V] |
| k_third_held | Pharsalus | BC 3.94.1 [V] |
| cav_never, k_cav_never | Pydna | Livy 44.42.2 [V] |
| allies_dismissed, k_allies_gone, k_phocians_ignored, k_thebans_yield | Thermopylae | Hdt 7.218-233 [V] |
| k_vets_waited, k_cav_away | Zama | Polybius 15.12.7, 15.14.7 [V] |

Kept, all attested. The windows marked "design" (Marathon k_wings_let_go, Leuctra k_no_camp_fight) place an
attested non-engagement in time. They do not invent one.

The `first_contact` checks with a "design" time penalise an early contact only by the timing miss (sd 15 min).
The pairing itself is always cited. This scores timing, not engagement, so they were kept.

Disposition checks: I filtered the 255 for "not given / no source / inferred / [U]". Of the 51 hits, all but one
are deployment frames at t0, or attested positions with a widened sd for the unstated part.

- **Changed:** Pharsalus `ph0930_pom_c2` (removed). It asserted that the Pompeian centre's rear lines stood 'still
  in order' at 09:30 on its start ground, a position its own description called "Inferred ... clock design".
  BC 3.95.1 dates the attack on the camp at midday. It does not say where the centre's rear lines stood at 09:30, so
  the check penalised a body for moving or fighting where the source is silent.

### Absence and participation

In `historical-v3.3`, `not_engaged` passes only if no qualifying contact
tick falls in the inclusive window. With the same commands, mode, face
and times, exactly one of `not_engaged` and `contact_in_window` passes.
A lull outside the window cannot create a contact inside it. The timing
uncertainty still sets partial credit. Each history minute containing
contact counts once, clipped to the window, even for a brief encounter.
The resulting count can exceed the time spent fighting.

The 15 training battles at seed 1 had 19 such absence checks. Holding
the `historical-v3.2` recordings fixed, nine showed no contact and seven
already failed. Three passed despite contact because the occupied minutes
were within one timing standard deviation. Only their flags and the
legacy grade-weighted pass rates change under this correction.

| Battle and check | Occupied minutes / timing sd | Retained credit | Legacy battle pass rate before → after |
|---|---:|---:|---:|
| Cowpens `k_legion_refused` | 2 / 10 | 98.0% | 61.70% → 58.51% |
| Hydaspes `k_craterus_late` | 11 / 30 | 93.5% | 65.66% → 63.64% |
| Pydna `k_cav_never` | 11 / 15 | 76.4% | 50.50% → 47.52% |

At Pydna, the separate `cav_never` event already failed at 16:49:26.
The 16:49:30 sample shows Macedonian cavalry #119 and Roman guard #286
both steady and in melee. At Cowpens, Legion cavalry #31 had a hold
order while Washington’s #14 attacked at 07:31:30. Contact refutes the
no-contact proxy alone. It cannot show that the reserve obeyed an order
to charge. The [Cowpens grading note](../grading/cowpens.md) explains
the historical claim.

The comparison uses the scenario files at `cdbff0c` with
`--seed 1 --inv --snap-every 30`. The tick log supplies the check values. The snapshots
illustrate particular encounters and can miss shorter ones. See
[`absence_window.rs`](../../../crates/sim/tests/absence_window.rs) for
the boundary, face filter and partial-credit tests.

## Effect

The score is information only. Engine and scoring changes are reported separately:

- Engine-side (scenario order), Pydna at 4 seeds: Macedonian losses p50 77.6% to 68.0%. The phalanx breaks at
  6810 s to 5850 s (16:23 to 16:07; Plutarch 22.1, 'within the hour' of 15:00). pd1615_mac_agema's close goes
  from 0.82 to 0.17 (fewer agema bodies still standing at 16:15: Paelignians break them earlier). k_cav_never is
  unchanged, 0.54 to 0.53: the Macedonian horse is engaged by the river guard's obj_taken re-tasking, which
  is W17's area (handoff).
- Scoring-side: Pharsalus loses one B disposition check. See the smoke below.
- Notes only (citations): Hastings, Agincourt, Marathon, Cynoscephalae, Zama. No engine effect.

Smoke (15 battles x 2 seeds, `BSIM_EVAL_INV=1`): invariants 0 violations; mean battle fidelity 76.2 -> 76.2.
Battles that move: Pydna 82.5 -> 80.6 (engine-only: the rom_cav order, traced above), Pharsalus 71.1 -> 72.3
(scoring-only: ph0930_pom_c2 removed). The other 13 are identical (their edits are notes only). `cargo test --release` passes.

## Handoffs

- W17: at Pydna the river guard's "objective taken: on against Macedonian horse" re-tasking brings the
  Macedonian horse into contact. Livy 44.42.2 says that horse fled unhurt (k_cav_never, grade A).
- Zama: Polybius 15.13.8 is read two ways, the principes standing firm or coming up in support. If a future source pass settles it as support,
  the principes' `move` behind the hastati should become a support order.

## Appendix: all orders with a trigger or a standing hold

| battle | # | command | kind | trigger (`when`) | attested? | source in note |
|---|---|---|---|---|---|---|
| agincourt | 7 | cav_w | attack | {enemy_near: {command: cav_w, dist: 330, gap: 330}} | **silent (see below)** | - |
| agincourt | 8 | cav_e | attack | {enemy_near: {command: cav_e, dist: 330, gap: 330}} | **silent (see below)** | - |
| agincourt | 9 | vanguard | attack | {any: [{routed: {command: cav_w, frac: 0.3}}, {routed: {command: cav_e | cited | Monstrelet: the mounted wing |
| agincourt | 10 | main | attack | {engaged: {command: vanguard}} | **silent (see below)** | - |
| agincourt | 11 | rear_foot | attack | {routed: {command: main, frac: 0.5}} | cited | Monstrelet [V |
| agincourt | 12 | rear_rest | leave_field | {routed: {command: main, frac: 0.5}} | cited | Monstrelet [V |
| agincourt | 13 | rear_cav | leave_field | {routed: {command: main, frac: 0.5}} | cited | Monstrelet [V |
| agincourt | 14 | eng_arch_w | attack | {all: [{engaged: {command: eng_ma_c}}, {ammo_below: {command: eng_arch | cited | Curry p.159 via conduct |
| agincourt | 15 | eng_wedge_w | attack | {all: [{engaged: {command: eng_ma_c}}, {ammo_below: {command: eng_wedg | cited | Curry p.159 via conduct |
| agincourt | 16 | eng_wedge_e | attack | {all: [{engaged: {command: eng_ma_c}}, {ammo_below: {command: eng_wedg | cited | Curry p.159 via conduct |
| agincourt | 17 | eng_arch_e | attack | {all: [{engaged: {command: eng_ma_c}}, {ammo_below: {command: eng_arch | cited | Curry p.159 via conduct |
| agincourt | 18 | eng_arch_w | move | {routed: {command: main, frac: 0.5}} | cited | Gesta Henrici Quinti ch. 13 [S] |
| agincourt | 19 | eng_wedge_w | move | {routed: {command: main, frac: 0.5}} | cited | Gesta Henrici Quinti ch. 13 [S] |
| agincourt | 20 | eng_wedge_e | move | {routed: {command: main, frac: 0.5}} | cited | Gesta Henrici Quinti ch. 13 [S] |
| agincourt | 21 | eng_arch_e | move | {routed: {command: main, frac: 0.5}} | cited | Gesta Henrici Quinti ch. 13 [S] |
| austerlitz | 6 | col1 | attack | {reached: {command: col1, frac: 0.3}} | cited | - |
| austerlitz | 27 | miloradovich | attack | {enemy_near: {command: col4, dist: 700, gap: 390}} | **silent (see below)** | - |
| austerlitz | 28 | kollowrath | attack | {enemy_near: {command: col4, dist: 700, gap: 390}} | **silent (see below)** | - |
| austerlitz | 29 | friant | attack | {after: {time: 10:15}} | **silent (see below)** | - |
| austerlitz | 30 | gudin | attack | {after: {time: 12:15}} | **silent (see below)** | - |
| austerlitz | 31 | st_hilaire | attack | {routed: {command: rguard_cav}} | cited | - |
| austerlitz | 34 | rguard_cav | attack | {engaged: {command: rguard_inf}} | **silent (see below)** | - |
| austerlitz | 35 | guard_cav | attack | {routed: {command: schiner, frac: 0.16}} | **silent (see below)** | - |
| austerlitz | 37 | nansouty | attack | {enemy_near: {command: nansouty, dist: 600, gap: 300}} | **silent (see below)** | - |
| austerlitz | 38 | hautpoul | attack | {enemy_near: {command: hautpoul, dist: 600, gap: 300}} | **silent (see below)** | - |
| austerlitz | 39 | kellermann | attack | {enemy_near: {command: kellermann, dist: 600, gap: 300}} | **silent (see below)** | - |
| austerlitz | 40 | liechtenstein | attack | {enemy_near: {command: liechtenstein, dist: 500, gap: 300}} | **silent (see below)** | - |
| austerlitz | 41 | vandamme | move | {zone_held: {zone: staro_vinohrady, side: fr}} | cited | - |
| austerlitz | 42 | vandamme | attack | {routed: {command: rguard_cav}} | cited | - |
| cannae | 6 | rom_inf_r | attack | {routed: {command: rom_cav_r, frac: 0.5}} | cited | Polybius 3.115.6-7: the wi |
| cannae | 7 | rom_inf_c | attack | {routed: {command: rom_cav_r, frac: 0.5}} | cited | Polybius 3.115.5 [V |
| cannae | 8 | rom_inf_l | attack | {routed: {command: rom_cav_r, frac: 0.5}} | cited | Polybius 3.115.6-7: the wi |
| cannae | 9 | car_cav_l | attack | {routed: {command: rom_cav_r, frac: 0.5}} | **silent (see below)** | - |
| cannae | 10 | car_cav_l | attack | {all: [{routed: {command: rom_cav_l, frac: 0.5}}]} | **silent (see below)** | - |
| cannae | 11 | car_lib_w | attack | {any: [{zone_held: {zone: pocket, side: rom}}, {fatigue_above: {comman | cited | Polybius 3.115.8-9: the Ro |
| cannae | 12 | car_lib_e | attack | {any: [{zone_held: {zone: pocket, side: rom}}, {fatigue_above: {comman | cited | Polybius 3.115.8-9 |
| cannae | 13 | car_cav_r | attack | {routed: {command: rom_cav_l, frac: 0.5}} | **silent (see below)** | - |
| cowpens | 3 | drag_r | attack | {routed: {command: militia, frac: 0.25}} | cited | NPS |
| cowpens | 5 | washington | attack | {any: [{engaged: {command: drag_r}}, {enemy_near: {command: militia, d | **silent (see below)** | - |
| cowpens | 6 | howard | withdraw | {enemy_near: {command: howard, dist: 90, gap: 50}} | **silent (see below)** | - |
| cowpens | 7 | howard | attack | {all: [{withdrawing: {command: howard, frac: 0.5}}, {enemy_near: {comm | cited | NPS brochure |
| cowpens | 9 | washington | attack | {routed: {command: brline, frac: 0.3}} | **silent (see below)** | - |
| cowpens | 10 | legion_cav | attack | {routed: {command: brline, frac: 0.4}} | cited | - |
| cynoscephalae | 4 | mac_left | move | {enemy_near: {command: mac_left, dist: 500}} | cited | Polybius 18.25.1-7: caught |
| cynoscephalae | 8 | rom_right | attack | {engaged: {command: rom_left}} | **silent (see below)** | - |
| cynoscephalae | 9 | rom_eleph | attack | {engaged: {command: rom_left}} | **silent (see below)** | - |
| cynoscephalae | 10 | rom_cav | attack | {engaged: {command: rom_left}} | **silent (see below)** | - |
| cynoscephalae | 11 | tribune | attack | {all: [{engaged: {command: mac_right}}, {routed: {command: mac_left, f | cited | Livy 33.9.8 'parvo cir |
| gaugamela | 5 | per_chariots_l | hold | (hold from start) | **silent (see below)** | - |
| gaugamela | 6 | per_scyth | attack | {enemy_near: {command: per_scyth, dist: 1100, gap: 460}} | cited | Arrian 3.13.1 |
| gaugamela | 7 | per_bact | attack | {enemy_near: {command: per_bact, dist: 900, gap: 520}} | cited | Arrian 3.13.1 |
| gaugamela | 8 | per_chariots_l | attack | {any: [{enemy_near: {command: per_chariots_l, dist: 480, gap: 220}}]} | **silent (see below)** | - |
| gaugamela | 9 | per_chariots_c | attack | {any: [{enemy_near: {command: per_chariots_c, dist: 480, gap: 420}}]} | **silent (see below)** | - |
| gaugamela | 10 | per_chariots_r | attack | {any: [{enemy_near: {command: per_chariots_r, dist: 480, gap: 420}}]} | **silent (see below)** | - |
| gaugamela | 11 | per_right | attack | {any: [{engaged: {command: per_scyth}}, {engaged: {command: per_bact}} | **silent (see below)** | - |
| gaugamela | 12 | per_indian | attack | {engaged: {command: mac_phalanx}} | **silent (see below)** | - |
| gaugamela | 13 | per_royal | attack | {enemy_near: {command: per_royal, dist: 380, gap: 300}} | **silent (see below)** | - |
| gaugamela | 14 | per_greeks | attack | {enemy_near: {command: per_greeks, dist: 300, gap: 200}} | **silent (see below)** | - |
| gaugamela | 15 | mac_menidas | attack | {enemy_near: {command: mac_light, dist: 350, gap: 220}} | cited | Arrian 3.13.3 [V |
| gaugamela | 16 | mac_prodromoi | attack | {enemy_near: {command: mac_light, dist: 350, gap: 220}} | cited | Arrian 3.13.3-4 [V |
| gaugamela | 17 | mac_flankguard | attack | {enemy_near: {command: mac_light, dist: 350, gap: 220}} | cited | Arrian 3.13.4 [V |
| gaugamela | 18 | mac_left | hold | {enemy_near: {command: mac_left, dist: 350, gap: 150}} | **silent (see below)** | - |
| gaugamela | 19 | tx_simmias | hold | {engaged: {command: mac_left}} | **silent (see below)** | - |
| gaugamela | 20 | mac_comp | attack | {engaged: {command: mac_left}} | cited | Arrian 3.14.2 [V |
| gaugamela | 21 | tx_polyperchon | attack | {engaged: {command: mac_left}} | **silent (see below)** | - |
| gaugamela | 22 | tx_meleager | attack | {engaged: {command: mac_left}} | **silent (see below)** | - |
| gaugamela | 23 | tx_perdiccas | attack | {engaged: {command: mac_left}} | **silent (see below)** | - |
| gaugamela | 24 | tx_coenus | attack | {engaged: {command: mac_left}} | cited | Arrian 3.13.1 |
| gaugamela | 25 | mac_hypasp | attack | {engaged: {command: mac_left}} | **silent (see below)** | - |
| gaugamela | 26 | mac_prodromoi | attack | {engaged: {command: mac_comp}} | **silent (see below)** | - |
| gaugamela | 27 | mac_rear | attack | {enemy_near: {command: mac_camp, dist: 300, gap: 300}} | **silent (see below)** | - |
| gaugamela | 28 | mac_comp | attack | {routed: {command: per_centre, frac: 0.5}} | **silent (see below)** | - |
| gaugamela | 29 | mac_prodromoi | attack | {routed: {command: per_centre, frac: 0.5}} | **silent (see below)** | - |
| gaugamela | 30 | mac_thess | attack | {any: [{routed: {command: per_centre, frac: 0.5}}, {routed: {command:  | cited | Arrian 3.15.3: Mazaeus' |
| hastings | 6 | bre_kn | attack | {engaged: {command: bre_inf}} | **silent (see below)** | - |
| hastings | 7 | nor_kn1 | attack | {engaged: {command: nor_inf}} | **silent (see below)** | - |
| hastings | 8 | nor_kn2 | attack | {engaged: {command: nor_inf}} | **silent (see below)** | - |
| hastings | 9 | odo | attack | {engaged: {command: nor_inf}} | **silent (see below)** | - |
| hastings | 10 | fla_kn | attack | {engaged: {command: fla_inf}} | **silent (see below)** | - |
| hastings | 11 | nor_kn1 | attack | {routed: {command: bre_inf, frac: 0.25}} | cited | - |
| hastings | 12 | nor_kn2 | attack | {routed: {command: bre_inf, frac: 0.25}} | **silent (see below)** | - |
| hydaspes | 2 | mac_phalanx | hold | (hold from start) | cited | Arrian 5.14 |
| hydaspes | 3 | mac_light | hold | (hold from start) | cited | Arrian 5.14 |
| hydaspes | 6 | ind_eleph | hold | (hold from start) | **silent (see below)** | - |
| hydaspes | 7 | ind_inf | hold | (hold from start) | **silent (see below)** | - |
| hydaspes | 8 | ind_cavl | hold | (hold from start) | **silent (see below)** | - |
| hydaspes | 9 | ind_cavr | hold | (hold from start) | **silent (see below)** | - |
| hydaspes | 10 | mac_alex | attack | {routed: {command: ind_son, frac: 0.5}} | **silent (see below)** | - |
| hydaspes | 11 | mac_horsearch | attack | {routed: {command: ind_son, frac: 0.5}} | **silent (see below)** | - |
| hydaspes | 12 | mac_horsearch | attack | {routed: {command: ind_son, frac: 0.6}} | cited | Arrian 5.15.2: Porus' so |
| hydaspes | 13 | mac_alex | attack | {routed: {command: ind_son, frac: 0.6}} | cited | Arrian 5.16 |
| hydaspes | 14 | mac_coenus | attack | {routed: {command: ind_son, frac: 0.6}} | cited | Arrian 5.16.3 |
| hydaspes | 15 | ind_cavr | attack | {any: [{enemy_near: {command: ind_cavl, dist: 450, gap: 130}}]} | **silent (see below)** | - |
| hydaspes | 16 | mac_phalanx | attack | {any: [{routed: {command: ind_cavl, frac: 0.4}}, {routed: {command: in | cited | Arrian 5.17.1-2: the Ind |
| hydaspes | 17 | mac_light | skirmish | {any: [{routed: {command: ind_cavl, frac: 0.4}}, {routed: {command: in | **silent (see below)** | - |
| hydaspes | 18 | mac_alex | attack | {any: [{routed: {command: ind_cavl, frac: 0.6}}]} | cited | Arrian 5.17.2-3 (Chinnoc |
| hydaspes | 19 | ind_eleph | attack | {enemy_near: {command: ind_eleph, dist: 420, gap: 220}} | **silent (see below)** | - |
| hydaspes | 20 | ind_inf | hold | {enemy_near: {command: ind_inf, dist: 330, gap: 10}} | cited | Arrian 5.15.6 [V |
| hydaspes | 21 | mac_craterus | attack | {routed: {command: ind_cavl, frac: 0.4}} | cited | Arrian 5.18.1: Craterus |
| hydaspes | 22 | mac_craterus | attack | {routed: {command: ind_centre, frac: 0.5}} | cited | Arrian 5.18.1: Craterus |
| hydaspes | 23 | mac_alex | attack | {routed: {command: ind_centre, frac: 0.5}} | **silent (see below)** | - |
| hydaspes | 24 | mac_phalanx | move | {routed: {command: ind_son, frac: 0.5}} | cited | Arrian 5.14 |
| hydaspes | 25 | mac_light | move | {routed: {command: ind_son, frac: 0.5}} | cited | Arrian 5.14 |
| hydaspes | 26 | mac_coenus | attack | {enemy_near: {command: mac_coenus, dist: 900, gap: 690}} | cited | Arrian 5.16 |
| leuctra | 2 | boeotian_cav | move | {routed: {command: spartan_cav, frac: 0.5}} | cited | - |
| leuctra | 4 | theban_column | attack | {enemy_near: {command: theban_column, dist: 150, gap: 90}} | cited | Diod. 15.55.3 |
| leuctra | 7 | boeotian_right | withdraw | {enemy_near: {command: boeotian_right, dist: 200, gap: 160}} | cited | Diod. 15.55.2-3 |
| leuctra | 12 | lac_right | move | {enemy_near: {command: lac_right, dist: 300, gap: 140}} | cited | Plut. Pel. 23.1-2 |
| leuctra | 13 | lac_right | attack | {all: [{engaged: {command: spartiates}}, {after: {time: 13:07}}]} | cited | Plut. Pel. 23.2: 'to su |
| leuctra | 14 | sacred_band | attack | {enemy_near: {command: lac_right, dist: 300, gap: 140}} | cited | Plut. Pel. 23.2 |
| leuctra | 15 | spartan_allies | withdraw | {any: [{routed: {command: spartan_army, frac: 0.3}}, {leader_lost: {co | cited | Xen. Hell. 6.4.14 [V |
| marathon | 1 | plataeans | attack | {enemy_near: {command: greek_army, dist: 330, gap: 250}} | **silent (see below)** | - |
| marathon | 3 | athens_left | attack | {enemy_near: {command: greek_army, dist: 330, gap: 250}} | **silent (see below)** | - |
| marathon | 5 | athens_centre | attack | {enemy_near: {command: greek_army, dist: 330, gap: 250}} | **silent (see below)** | - |
| marathon | 7 | athens_right | attack | {enemy_near: {command: greek_army, dist: 330, gap: 250}} | **silent (see below)** | - |
| marathon | 8 | persian_centre | attack | {engaged: {command: athens_centre}} | cited | Hdt 6.113 |
| marathon | 9 | plataeans | attack | {routed: {command: persian_w, frac: 0.4}} | cited | Hdt 6.114 |
| marathon | 10 | athens_left | attack | {routed: {command: persian_w, frac: 0.4}} | cited | Hdt 6.114 |
| marathon | 11 | athens_right | attack | {routed: {command: persian_e, frac: 0.4}} | cited | Hdt 6.114 |
| marathon | 12 | plataeans | attack | {routed: {command: persian_centre, frac: 0.5}} | cited | Hdt 6.113-115 [V |
| marathon | 13 | athens_left | attack | {routed: {command: persian_centre, frac: 0.5}} | cited | Hdt 6.113-115 [V |
| marathon | 14 | athens_centre | attack | {routed: {command: persian_centre, frac: 0.5}} | cited | Hdt 6.113-115 [V |
| marathon | 15 | athens_right | attack | {routed: {command: persian_centre, frac: 0.5}} | cited | Hdt 6.113-115 [V |
| pharsalus | 1 | cae_l1 | attack | {enemy_near: {command: cae_l1, dist: 210, gap: 175}} | cited | BC 3.93 |
| pharsalus | 3 | cae_l2 | move | {engaged: {command: cae_l1}} | **silent (see below)** | - |
| pharsalus | 4 | cae_l2 | attack | {any: [{fatigue_above: {command: cae_l1, value: 0.75}}, {routed: {comm | cited | Caesar BC 3.89 holds bac |
| pharsalus | 6 | cae_c1 | attack | {enemy_near: {command: cae_c1, dist: 210, gap: 175}} | cited | BC 3.93 |
| pharsalus | 8 | cae_c2 | move | {engaged: {command: cae_c1}} | **silent (see below)** | - |
| pharsalus | 9 | cae_c2 | attack | {any: [{fatigue_above: {command: cae_c1, value: 0.75}}, {routed: {comm | cited | BC 3.89 |
| pharsalus | 11 | cae_r1 | attack | {enemy_near: {command: cae_r1, dist: 210, gap: 175}} | cited | BC 3.93 |
| pharsalus | 13 | cae_r2 | move | {engaged: {command: cae_r1}} | **silent (see below)** | - |
| pharsalus | 14 | cae_r2 | attack | {any: [{fatigue_above: {command: cae_r1, value: 0.75}}, {routed: {comm | cited | BC 3.89 |
| pharsalus | 15 | cae_l3 | attack | {all: [{any: [{engaged: {command: cae_l1}}, {engaged: {command: cae_c1 | cited | Caesar's signal to the t |
| pharsalus | 16 | cae_c3 | attack | {all: [{any: [{engaged: {command: cae_l1}}, {engaged: {command: cae_c1 | cited | Caesar's signal to the t |
| pharsalus | 17 | cae_r3 | attack | {all: [{any: [{engaged: {command: cae_l1}}, {engaged: {command: cae_c1 | cited | Caesar's signal to the t |
| pharsalus | 18 | cae_cav | attack | {enemy_near: {command: cae_cav, dist: 400, gap: 300}} | cited | Caesar's horse meet the |
| pharsalus | 19 | cae_fourth | attack | {any: [{routed: {command: cae_cav, frac: 0.3}}, {enemy_near: {command: | cited | Caesar's pre-arranged si |
| pharsalus | 20 | cae_fourth | attack | {routed: {command: pom_cav, frac: 0.5}} | cited | BC 3.93 |
| pharsalus | 21 | pom_cav | attack | {any: [{any: [{engaged: {command: pom_l1}}, {engaged: {command: pom_c1 | cited | Caesar's right (BC 3.86 |
| pharsalus | 22 | pom_cav | attack | {routed: {command: cae_cav, frac: 0.4}} | cited | Caesar's horse giving wa |
| pharsalus | 23 | pom_light | skirmish | {any: [{any: [{engaged: {command: pom_l1}}, {engaged: {command: pom_c1 | cited | BC 3.93 |
| pharsalus | 24 | pom_light | skirmish | {routed: {command: cae_cav, frac: 0.4}} | cited | Caesar's flank Rule (com |
| pharsalus | 25 | pom_hq | leave_field | {routed: {command: pom_cav, frac: 0.5}} | cited | BC 3.94 |
| pydna | 1 | mac_thracians | attack | {enemy_near: {command: mac_thracians, dist: 350, gap: 220}} | **silent (see below)** | - |
| pydna | 2 | mac_phalanx | attack | {engaged: {command: rom_guard}} | cited | Plutarch 18: the Bronze-sh |
| pydna | 3 | mac_light_w | skirmish | {engaged: {command: rom_guard}} | cited | Plutarch Aem. 18.1-2 [V |
| pydna | 4 | mac_light_e | skirmish | {engaged: {command: rom_guard}} | cited | Plutarch Aem. 18.1-2 [V |
| pydna | 5 | rom_pael | attack | {enemy_near: {command: rom_pael, dist: 110, gap: 45}} | cited | Plutarch 20.1 |
| pydna | 6 | rom_main | attack | {all: [{engaged: {command: mac_phalanx}}, {after: {time: 15:40}}]} | cited | Plutarch 20.4 |
| pydna | 7 | rom_nasica | attack | {all: [{engaged: {command: mac_phalanx}}, {after: {time: 15:40}}]} | cited | Livy 44.40.9-10 |
| pydna | 8 | mac_cav | leave_field | {leader_lost: {command: macedon}} | **silent (see below)** | - |
| pydna | 9 | rom_cav | attack | {fought: {command: rom_guard}} | cited | Plutarch and Livy are sile |
| thermopylae | 2 | phocians | withdraw | {enemy_near: {command: phocians, dist: 200, gap: 150}} | cited | Hdt 7.218 |
| thermopylae | 4 | hydarnes | attack | {reached: {command: hydarnes, frac: 0.5}} | cited | Hdt 7.225 [V |
| thermopylae | 6 | wave2 | attack | {engaged: {command: wave1}} | cited | Hdt 7.223: 'they fell |
| thermopylae | 7 | wave3 | attack | {engaged: {command: wave2}} | **silent (see below)** | - |
| thermopylae | 13 | spartans | withdraw | {zone_held: {zone: greek_rear, side: persian}} | cited | Hdt 7.225 [V |
| thermopylae | 14 | thespians | withdraw | {zone_held: {zone: greek_rear, side: persian}} | cited | Hdt 7.225 [V |
| thermopylae | 15 | helots | withdraw | {zone_held: {zone: greek_rear, side: persian}} | cited | Hdt 7.225 [V |
| thermopylae | 16 | thebans | surrender | {zone_held: {zone: greek_rear, side: persian}} | cited | Hdt 7.233 [V |
| waterloo | 25 | kempt | attack | {any: [{enemy_near: {command: kempt, dist: 110, gap: 37}}, {enemy_near | cited | - |
| waterloo | 26 | pack | attack | {any: [{enemy_near: {command: kempt, dist: 110, gap: 37}}, {enemy_near | cited | - |
| waterloo | 27 | union | attack | {enemy_near: {command: union, dist: 250, gap: 250, kind: foot}} | **silent (see below)** | - |
| waterloo | 28 | household | attack | {enemy_near: {command: union, dist: 250, gap: 250, kind: foot}} | **silent (see below)** | - |
| waterloo | 29 | jacquinot | attack | {any: [{routed: {command: donzelot, frac: 0.2}}, {routed: {command: ma | **silent (see below)** | - |
| waterloo | 30 | delort | attack | {any: [{routed: {command: donzelot, frac: 0.2}}, {routed: {command: ma | **silent (see below)** | - |
| waterloo | 31 | quiot | move | {routed: {command: donzelot, frac: 0.4}} | cited | Wikipedia |
| waterloo | 32 | donzelot | move | {routed: {command: donzelot, frac: 0.4}} | cited | Wikipedia |
| waterloo | 33 | marcognet | move | {routed: {command: donzelot, frac: 0.4}} | cited | Wikipedia |
| waterloo | 34 | durutte | move | {routed: {command: donzelot, frac: 0.4}} | cited | Wikipedia |
| waterloo | 51 | oldguard_plan | attack | {routed: {command: youngguard, frac: 0.3}} | **silent (see below)** | - |
| waterloo | 56 | maitland | attack | {enemy_near: {command: maitland, dist: 100, gap: 38}} | cited | - |
| waterloo | 57 | halkett | attack | {enemy_near: {command: maitland, dist: 120, gap: 70}} | **silent (see below)** | - |
| waterloo | 58 | adam | attack | {enemy_near: {command: maitland, dist: 150, gap: 100}} | **silent (see below)** | - |
| waterloo | 59 | detmers | attack | {enemy_near: {command: maitland, dist: 150, gap: 100}} | **silent (see below)** | - |
| waterloo | 60 | vivian | attack | {routed: {command: middleguard, frac: 0.3}} | **silent (see below)** | - |
| waterloo | 61 | vandeleur | attack | {routed: {command: middleguard, frac: 0.3}} | **silent (see below)** | - |
| waterloo | 62 | orange | attack | {any: [{routed: {command: middleguard, frac: 0.4}}, {after: {time: 20: | **silent (see below)** | - |
| waterloo | 63 | hill | attack | {any: [{routed: {command: middleguard, frac: 0.4}}, {after: {time: 20: | **silent (see below)** | - |
| waterloo | 64 | picton | attack | {any: [{routed: {command: middleguard, frac: 0.4}}, {after: {time: 20: | **silent (see below)** | - |
| waterloo | 77 | kempt | move | {all: [{fought: {command: kempt}}, {routed: {command: derlon, frac: 0. | cited | - |
| waterloo | 78 | pack | move | {all: [{fought: {command: pack}}, {routed: {command: derlon, frac: 0.5 | cited | - |
| zama | 7 | rom_vel | withdraw | {enemy_near: {command: rom_vel, dist: 220, gap: 120}} | **silent (see below)** | - |
| zama | 8 | rom_hast | attack | {routed: {command: car_eleph, frac: 0.4}} | cited | Polybius 15.12.2-4: the el |
| zama | 9 | rom_prin_w | move | {routed: {command: car_eleph, frac: 0.4}} | **silent (see below)** | - |
| zama | 10 | rom_prin_e | move | {routed: {command: car_eleph, frac: 0.4}} | **silent (see below)** | - |
| zama | 11 | rom_tri_w | move | {routed: {command: car_eleph, frac: 0.4}} | **silent (see below)** | - |
| zama | 12 | rom_tri_e | move | {routed: {command: car_eleph, frac: 0.4}} | **silent (see below)** | - |
| zama | 13 | rom_prin_w | attack | {routed: {command: car_second, frac: 0.5}} | cited | Polybius 15.14.3-4 |
| zama | 14 | rom_prin_e | attack | {routed: {command: car_second, frac: 0.5}} | cited | Polybius 15.14.3-4 |
| zama | 15 | rom_tri_w | attack | {routed: {command: car_second, frac: 0.5}} | cited | Polybius 15.14.3-4 |
| zama | 16 | rom_tri_e | attack | {routed: {command: car_second, frac: 0.5}} | cited | Polybius 15.14.3-4 |
| zama | 17 | rom_hast | attack | {routed: {command: car_mercs, frac: 0.45}} | cited | Polybius 15.13.6-8: the me |
| zama | 18 | rom_hast | attack | {routed: {command: car_second, frac: 0.5}} | cited | Polybius 15.14.2-5 |
| zama | 19 | car_vets | hold | (hold from start) | cited | Polybius 15.12.7 |
