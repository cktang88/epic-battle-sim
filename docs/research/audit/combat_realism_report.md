# Combat and morale realism: Hastings, Agincourt, Marathon, Thermopylae, Zama, Pharsalus, Cannae, Cynoscephalae

Base: main 1edd723. Every new behaviour is behind a Tuning switch that defaults to 0 (old behaviour); with the
switches off, runs are bit-identical. A/B on the pod with `podab.sh` (4 seeds, extended while unclear).
Thresholds for the summed real-battle delta: ±24 at 4 seeds, ±17 at 8, ±12 at 16.

## New switches

| switch | what it does | where |
|---|---|---|
| `cav_strike` | Horses that refuse a steady hedge still carry their riders up to it: blows are exchanged at the ordinary melee rate for the 30-90 s the squadron swirls there, then it wheels off. Replaces the casualty part of `refuse_cost` (counted once). | combat.rs `strike_bout` |
| `resupply` | Missile men with a supply point (`supply` on a unit group: `at`, `loads`, `quiver`, `handle_s`) who empty their quivers under an order to shoot go back in loose order, take up one quiver and come on again. With the switch on the man carries one quiver (`quiver`) and the rest is at the carts. | tactics.rs `decide_attack`, combat.rs refill, movement.rs (two guards), command.rs (retarget guard) |
| `rally_recharge` | Horse that rallies after routing does not take up again, on its own, the attack order it broke under; it holds where it rallied until a new order reaches its command. | command.rs `rejoin_order` |
| `eleph_flank` | Elephants take no flank/rear-threat drain (an elephant line has no flank to turn; its `men` are crews, so any company beside it weighed 40x). Wounds, missiles and fear shocks still act. | morale.rs |

Data: `scenarios/hastings.json` gives each Norman archer group a `supply` (one quiver of 24 arrows = 0.6 of the
40-arrow load, the baggage at y 1090 behind the knights, ~400 m behind the firing line, 9 further quivers). It is read only with `resupply` on.

Micro tests (scenarios/tests/): `shield_wall_vs_archery`, `knights_vs_shield_wall`, `archer_resupply`,
`thin_vs_deep_centre`.


## 1. Hastings: the early fyrd rout

**Repro now (1edd723).** Seed 0, Fyrd (eastern shires) 1: 475 → 375 men by 09:55 (100 lost, 21%) to shortbows at
160 m; morale 0.89 → 0.75 at 09:30, recovering to 0.87 before contact. The review's 0.46 and the rout at 10:00 no
longer reproduce on this commit (other engine changes since), but the casualty rate does, and so does the early
breaking of other fyrd blocks (W1 at 10:02, E5 10:54, E6 11:39). Drain budget before English routs (seed 0):
unanswered fire 31%, flank 27%, loss 16%.

**Root causes.**
1. *The archery rate.* The archers carried 3 loads of 40 arrows (120 a man; the scenario's `ammo: 3.0`, no source)
   and shot them off at 6/min from 09:07 to 09:50, every man in the block loosing. The sim's per-arrow casualty
   rate at 160 m against the shield wall is 0.0017 (p_hit 0.024 x 0.85 target x quality, lethality 0.5, defeat
   0.27 against missile 0.35 + shield 0.22). The geometric model (`fire_geo` + `fire_cover`) gives the same rate:
   70% of hits fall into the rear ranks, 91% of those stopped by raised shields, the remainder is the front rank.
   So the per-arrow rate is consistent with the shield geometry; what is not sourced is the magazine. A man
   carries a quiver (the war sheaf of 24, conduct/agincourt.md 5.2 [L]); the rest of the day's arrows were in the
   carts (Bayeux Tapestry: the arms cart; archers with full quivers in the last phase), so the archery comes in
   bouts separated by the walk back. That is bug 3, and its mechanism fixes the rate (below).
2. *The unanswered-fire drain is a flat constant* (`m_unanswered` 0.03/min whenever `incoming_tick > 0`), on top
   of the loss, suppression and fear-shock terms caused by the same arrows (morale audit #6: four terms, one
   cause). In the micro test it is 56% of the wall's drain. The formula already exists as `fire_harm` (unanswered
   fire multiplies the harm it does; no harm, no drain). A/B on the whole suite, 16 seeds: **-15.4, WORSE**
   (Hastings +2.7, Gaugamela -5.4, Thermopylae -4.4, the rest within ±2). Not recommended alone; it is the right
   formula but something in Gaugamela/Thermopylae relied on the flat drain (not traced in this pass).

**Mechanism adopted for the rate: `resupply`** (see bug 3). Seed 0, E1: 475 → 451 by 09:55 (5%, was 21%), morale
0.88-0.89 through the first hour. Micro test `shield_wall_vs_archery` (2 x 160 archers at ~180 m, fyrd 475 under a
Leofwine-like earl), 4 seeds:

| | wall routs | lost by 30 min |
|---|---|---|
| old (2 loads on the man) | 4/4, at ~15 min | 18.9% |
| `resupply` | 0/4 | 10.9% |
| `resupply` + `fire_harm` | 0/4 | 10.9% |

The test's 6% bound at 30 min is a judgment [J] (no source gives a figure); it still fails, because two quivers
in 30 min at 0.17-0.3% per arrow is still ~50 men. The remaining question is per-arrow lethality at long range
against shields, which has no sourced anchor in docs/research (missile_and_firearms.md 1.1: "quantitative
sub-results are not established").

## 2. Hastings: the knights never fight

**Measured (seed 0, 1edd723).** 28 refusals, and 36 knight-body routs; the knights that are not refused do close
and fight ~40 s before the recoil rule takes them off (e.g. Breton knights 6, 11:49-11:50). Norman losses 2.5-8.8%.

**Root causes.**
1. A refusal (`p_ref` ≈ 0.6 against a steady shield wall: refuse_k x resist 0.85 x steadiness x (1 - 0.35 q)) ends
   in 30-90 s of milling with no blows on either side. The sources describe riders closing and striking, not
   horses stopping short.
2. The blows themselves are tiny: at the engine's stable melee rate (0.0006 casualties per engaged man-minute,
   melee_lethality_report.md: 0.0003-0.0006 is the calibrated stable rate) a 30-90 s bout over 30 m of front
   costs 0.04-0.12 men a side.
3. Many knight bodies rout from the army-wide drain ("army 52%" of Norman drain), not from fighting.

**Mechanism: `cav_strike`.** On a refusal against foot, the riders exchange blows for the milling time (30-90 s,
the 30-90 s melee phase of cavalry_charges.md 6 [E]) at the ordinary melee rate both ways (melee_power x
casualty_mult over the overlap of the fronts), with no impact, push or break-before; then the squadron wheels off
as before. The casualty part of `refuse_cost` is skipped when it is on (the same men, counted once).
Sources: WP Gesta II.17 [V] ("fought with swords ... for some time with the utmost violence"), II.21-22 [V];
Bayeux Tapestry.

**Result.** Correct in form, negligible in size: per bout 0.04-0.12 casualties a side, so Hastings Norman losses
barely move (seed 0: 4.4% → 6.0%, seed 1 2.7% → 3.4%). Pod A/B, whole suite, 4 seeds: **-1.3, UNCLEAR**
(extending; see the addendum). Disposition (local, 8 seeds): Hastings 70.5% → 70.5%, Agincourt 95.9% → 95.9%.
Micro test `knights_vs_shield_wall`: kn losses median 8 → 9, wall 2 → 2.

**What is missing** is not the switch but the melee rate: ~25% Norman losses over a day of contact needs about
0.004 per engaged man-minute, ~8x the stable rate the engine is calibrated to. That is the global melee
calibration (melee_lethality_report.md, `leth_*`), not a Hastings fix. `refuse_mem`/`refuse_max` reduce the
number of approaches and so make it worse; not recommended for Hastings.

## 3. Archer ammunition and resupply

**Root cause.** No resupply exists, so the magazine (`ammo` loads) is the whole day's arrows; scenarios set it high
(Hastings 3 x 40) to have archery at all, and it is then shot off in 50 minutes. `bow_empty_k >= 2` refills a load
in place after v idle minutes, which is a constant, not a mechanism.

**Mechanism: `resupply`** + unit field `supply {at, loads, quiver, handle_s}`. With the switch on the man carries
`quiver` (one load); when the quivers are empty under an order to shoot (style fire/skirmish), the body goes back
to `at` in loose order (passing its own lines, as skirmishers do), takes up one quiver in `handle_s` (60 s [D]),
re-forms and comes on again, while `loads` last. Men sent in hand to hand (Agincourt's archers with hatchets)
are not affected: only bodies ordered to shoot go back.

**Sources.** Quiver: the war sheaf of 24 (conduct/agincourt.md 5.2 [L]). Carts: Bayeux Tapestry (arms cart; full
quivers in the last-phase border) [S]; WP II.21-22 [V] (archery again at the end); Wace (high shooting late) [S];
Plutarch, Crassus 25.1 (camels laden with arrows). I found no passage in WP or the Carmen that says the archers
*fell back* to replenish [U]; the round trip is the physical consequence of carts behind the line. The cart's
contents are not in any source: 9 quivers a man [D].

**Hastings data:** supply at y 1090 behind the knights (~400 m behind the firing line), quiver 0.6 (24 of 40), 9 loads. Seed 0, Norman
archers 4: shoot 09:07-09:13, back at the carts 09:22, forward again, shoot 10:10-10:16, 10:40-10:46, 10:55-...;
a cycle of ~30 min, and arrows are left for the 15:30 order.

**Agincourt:** not given a supply. The archers' arrows ran out and they fell on with hatchets, stakes and swords
(Gesta; Curry p.159 via conduct 4.7); no source puts the carts within reach during the fight, and the scenario's
`ammo_below` triggers rely on that. **Carrhae:** `horse_archers_camel_resupply` keeps `ammo: 4` (camels modelled
as magazine); it could use `supply` at the camel train, not changed here.

**Micro test `archer_resupply`** (200 archers vs a block, 3 h): casualties 37 → 129 (more than one quiver),
10:30 losses 6.2% → 7.7%.

**A/B.** Hastings only (the only scenario with `supply`): pod 4 seeds **-1.0** (first version, archers returned in
close order). Local 8 seeds: disposition **70.5% → 79.4%**, battle fidelity 63.8 → 60.8 (outcome checkpoints: with
the wall holding, the Normans win less often by dusk; the English break was coming from the early routs).
Final version (loose order going back) on the pod: see addendum.

**Audit (Hastings, 6 seeds, every 300 s).** overlap 1.57 → 2.51, xcross 0.20 → 0.31, face_pct 15.9 → 23.0,
drift 0.39 → 0.09, edge 3.59 → 0.61, rout_thru 0.03 → 0.02. The worse terms are not the archers: the overlap pairs
that grow are Norman infantry with Norman infantry, and the face flags are knights withdrawing after a refusal
(Withdraw faces the way it rides) and housecarls. With the wall standing, the Norman army stays on the field
longer (base: Normans BROKE 11:48-14:13 in several seeds), so these existing engine faults (facing, front
fragmentation: engine-realism agent) are sampled more. Still, the audit gets worse, so **not recommended for
adoption yet**; adopt once the facing/front work lands, or with it.

## 4. Marathon: the thin centre is never broken

**Root cause (seed 1).** Athenian centre (4 deep) against Persians and Sakae (15 deep): per pair the Athenian
pressure is ~160 against ~117 (debug `BSIM_DEBUG_MELEE`). In `melee_power` the pressure is engaged x q x coh x
fatigue x morale x mass x depth_f x armour x charge x crowd x slope x terrain x sqrt(melee_mult):
- depth_f 1.35 (4 ranks) vs 1.78 (15 ranks), ratio 1.32 (depth_k 0.5, ln law, push_depth_report.md);
- quality 0.976 vs 0.815 (hoplite q 0.68, sparabara 0.45);
- armour 1.275 vs 0.875 (0.6 + melee + 0.5 shield: "big shields let a front rank lean in");
- melee_mult sqrt(1.1) vs sqrt(0.8).
The depth advantage (x1.32) is undone by quality x armour x formation (x1.75). The Persian kill power against
hoplite armour is 0.18 per blow (pen 0.4 vs 0.675), so Greek dead are 0.00017 per engaged man-minute: no shove,
no collapse, no pursuit, so 3-14 dead and no Callimachus.

The Persian centre is `persian_sparabara` (q 0.45), the generic line infantry; Herodotus 6.113 says the centre
was the Persians proper and the Sakae, the best of the army. That is scenario data (a): the Immortal-type unit
(q 0.72, melee 0.3) is a closer match; not changed here because it is a scenario decision for the Marathon
reviewer. On the engine side, the armour term in the *pressure* (separate from protection in the casualty
term) and the ln depth law are where a 15-deep column fails to out-push 4 ranks; they were set by the push_depth
work against Leuctra, so changing them is a suite-wide calibration, not attempted.

Micro test `thin_vs_deep_centre` (540 hoplites 4 deep vs 2,000 Persians 15 deep, same front): **fails** (77%:
the thin line does not break) and records the bug.

## 5. Agincourt: a routed mounted wing rallies and charges again

**Root cause.** `rejoin_order` re-applies the command's standing order to a rallied body. For the wings that
order is the 10:40 charge, so a squadron that rallied (10:54-11:01 in seed 4) rides at the English again on the
same order; in seed 4 a wing body broke York's battle 2 at 12:41 (charge on its rear, p_break 1.95).

**Mechanism: `rally_recharge`.** A mounted body that rallies holds where it rallied if its command's active order
is an attack issued before its rout; a fresh order (issued after) is followed as usual. Sources: Monstrelet I.147
[V] (the wings' wounded horses ran through the van and did not return; the last charge was a new order by Marle
and Fauquembergues); cavalry_charges.md 5-6 (5-20 min disordered even when not broken; blown horses need 30-60
min) [E/K].

**Result (seed 4).** No re-charge; the wing bodies rally and stand. York's battle 2 still routs at 12:40, from
losses while standing 15 m from French foot (lr 0.008-0.013) - a separate end-phase fight, not the horse.
Local 8 seeds: Agincourt disposition 95.9 → 95.7, battle fidelity 87.7 → 84.7. Pod, whole suite, 4 seeds:
**-16.0, UNCLEAR** (extending). Audit (Agincourt, 4 seeds): overlap 0.04 → 0.02, edge 18.0 → 7.3, but rout_thru
0 → 0.18, drift 0.09 → 0.18, spread 10.9 → 13.4: mixed.

## 6. Thermopylae: the frontal Persians never reach the wall

**Not morale or combat.** Seed 1: the Archer hazarabam bodies are Steady, ordered to attack (1450,356), and stand
`Moving` at (805,323) from 09:30 to the end with no drain (L/F/U/C all ~0). They are blocked by friendly bodies
and fugitives jammed in the West Gate narrows (review: "fugitives jam at a single point in a defile"). That is
movement (engine-realism agent: fugitives, blocked friends), not mine.

## Roman review items

1. **Supports crush the line ahead under press_k (Cannae, Hastati C 4).** Does not reproduce on 1edd723: seed 1,
   07:02-07:13, cohesion 0.99-0.98, no press. Fixed by the engine work since (close_k / front_k).
2. **Supporting lines add no push weight.** Not addressed (time). Depth enters push only through the body's own
   ranks (depth_f); a second line behind adds nothing unless it presses in (press_friend, which compresses the
   front instead). Adding it must not double count with depth_f for bodies that are one deep formation.
3. **Zama veterans break before contact from the army drain.** Seed 1: the veterans' only drain is the army term
   A 0.01 → 0.06/min from 07:46 (plus contagion 0.01), morale 0.8 → 0.19 by 08:09, no losses. Root cause: the
   standing drain `m_army_drain x demoralization` reaches every body of the side. I tried a sight gate (`army_seen`:
   the drain only for bodies in the fight or that can see their side's flight; Polybius 15.16.4): it does not help,
   because the fugitives of the first two lines come straight back onto the veterans (Polybius 15.13.9-10: they
   were kept off with levelled spears), so the veterans *do* see the flight, and held anyway. Removed. The sourced
   fix is to drop the standing drain for a one-time shock (`army_news`); alone it is **-53.4 WORSE** at 4 seeds
   (Pharsalus -24.5, Austerlitz -9.6, Zama -9.3, Hydaspes -8.0): the suite is calibrated on the drain
   (morale_mechanisms_report.md: needs the whole morale base B1 to work). Not fixable in isolation.
4. **Pharsalus: Caesar's first line routs within 30 minutes.** Seed 1, IX/VIII 1st line 3: from 07:11 its push
   pressure falls to 0 (s = -1.00 every tick), cohesion 0.95 → 0 in 4 minutes with 3 casualties, X (push+shock)
   0.08/min, rout 07:16. With press_k 0 it still routs (07:28), so the press packing is part of it, not all.
   Not resolved.

## Hellenistic review items

1. **Elephants rout before contact (Cynoscephalae).** Seed 3: Flank drain F 0.17/min from contact at 09:22,
   morale 0.73 → 0.22 in 2 minutes, rout 09:24. Root cause: the flank weight is enemy men over own men, and the
   elephant body's men are its 24 crews, so any enemy company beside the 240 m line weighs 1 (full m_rear).
   **`eleph_flank`** removes the flank/rear-threat term for elephants (losses, fire and shock stay). Seed 3 no
   rout; seed 4 still destroyed at 09:28-09:29 by velite javelins (tag bonus vs elephants: L 2.67, X 5.10). Local 8
   seeds: Cynoscephalae fidelity 65.4 → 68.7 (disposition 72.7 → 73.5), Zama 80.0 → 83.1, Hydaspes 77.8 → 73.1.
   Pod: see addendum.
2. **A column struck from the front holds.** Not addressed.
3. **Hydaspes dead / phalanx breaks.** Not addressed; `eleph_flank` lowers Hydaspes locally (-4.7).
4. **Cynoscephalae Roman losses 5-7x.** Seed 1, Roman casualties by cause: pursuit 3,413, melee 2,541, crush
   1,177, fire 148. The Roman left breaks under the phalanx and is pursued (pursuit model) and crushed (press_k).
   Not addressed.

## Micro tests (defaults → switches on)

| test | default | with switches |
|---|---|---|
| shield_wall_vs_archery | wall routs 4/4; 18.9% at 30 min | holds 4/4 (`resupply`); 10.9% |
| knights_vs_shield_wall | kn 8, wall 2 lost | 9 / 2 (`cav_strike`) |
| archer_resupply | 37 casualties in 3 h | 129 (`resupply`) |
| thin_vs_deep_centre | thin line never breaks (fails) | unchanged |

## Recommendations

| switch | recommendation |
|---|---|
| `resupply` | Mechanism right and sourced; Hastings disposition +8.9 (local 8 seeds), the wall holds through the archery. Audit worse in Hastings through the longer Norman presence (facing/front faults). **Hold**; adopt together with the engine-realism facing/front work. |
| `cav_strike` | Correct in form, effect negligible at the stable melee rate; neutral. **Adopt only with** a melee-rate decision; no harm adopting alone if the A/B stays neutral. |
| `rally_recharge` | Fixes the Agincourt re-charge; -16 at 4 seeds, unclear. Decide on the 8-seed result. |
| `eleph_flank` | Fixes the elephant rout before contact; decide on the pod result. |
| `fire_harm` (existing) | Right formula for the unanswered-fire double count; WORSE alone (-15.4 at 16 seeds). |
| `army_news` (existing) | Root fix for the Zama veterans; WORSE alone (-53.4). Needs the B1 morale base. |


## Addendum: pod A/B results (whole suite unless noted; real-battle sums)

| switch | 4 seeds | 8 seeds | per battle (largest) | verdict |
|---|---|---|---|---|
| `cav_strike` | -1.3 | -5.8 | seeds 5-8: Gaugamela -4.6, Hydaspes -4.6, Cannae +4.7, Hastings -2.2 | neutral (inside ±17) |
| `rally_recharge` | -16.0 | -8.3 | seeds 1-4: Agincourt -5.3; seeds 5-8: Cannae +8.2, Gaugamela -3.6, Hastings -2.9 | neutral (inside ±17); 16-seed stage left running (`podget.sh cmb_rr_b16 cmb_rr_v16`) |
| `eleph_flank` | +1.6 | running | Zama +1.6, Cynoscephalae +1.0, Hydaspes -0.5 | neutral at 4 seeds (`podget.sh cmb_ef_b8 cmb_ef_v8`) |
| `resupply` (Hastings only, final code) | Hastings -2.8 | running | | neutral on score; disposition +8.9 locally |
| all three of cav_strike + resupply + rally_recharge | -18.7 | cancelled | Agincourt -5.3, Cannae -4.2 | unclear |
| `fire_harm` (existing) | -3.2 | -15.2 (16: -15.4) | Gaugamela -5.4, Thermopylae -4.4, Hastings +2.7 | WORSE at 16 |
| `army_news` (existing) | -53.4 | | Pharsalus -24.5, Austerlitz -9.6, Zama -9.3 | WORSE |

Defaults are bit-identical to 1edd723 (Hastings, Agincourt, Cynoscephalae, Zama seed 2 summaries compared).
