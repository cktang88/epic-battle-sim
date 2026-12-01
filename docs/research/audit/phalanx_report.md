# Phalanx battles: gaps in the hedge, ground, Roman rank depth, Leuctra, Cynoscephalae

Round 2, tag `pl_`. Base for every A/B is main at the time (1f21228, then 58766c1). Pod suites are 4 seeds; the
summed-delta band at 4 seeds is +-40.

## Summary

| Item | Change | Pod (real battles, 4 seeds) | Adopted |
|---|---|---|---|
| Pydna: gaps in the pike hedge | `pike_gap_k` (combat.rs `pike_gap`, shared `open_breach`) | in the bundle below | **yes, default 1** |
| Pydna: ground | rocky circles removed from the plain in front of the Roman line | in the bundle | yes |
| Pydna/Cynoscephalae: Roman quality | P6 (geometry agent's patch): type quality, experience carries service | in the bundle | yes |
| Phalanx at rest on broken ground | `ground_dress_k` (morale.rs regen capped at the ground's order) | +3.2 with the above | **no, default 0**: friend-overlap invariants rose |
| Roman rank depth | `manipular` rank_d 1.2 -> 1.8 m; Cannae lines re-laid | -0.6 | yes |
| Cynoscephalae: elephants, Nicanor's march order | one body per beast; the left moves in march order and forms only when the Romans come near | in the bundle | yes |
| Leuctra: column's run trigger | run only after the horse fight is decided | Leuctra -1.7 | no (audit face_pct +12 at Leuctra) |
| `army_news` on top of the bundle | - | -38.2 | no |

Final bundle (P6 + Pydna ground + pike_gap_k 1 + rank_d + Cannae + Cynoscephalae data) against main 58766c1:
**-1.2** (neutral). Cynoscephalae +3.8, Zama +4.6, Cannae +0.7, Pydna -5.1, Pharsalus -2.4, Leuctra -1.7 (noise:
no Leuctra change in the bundle), Gaugamela -1.3. Micro tests: horse_archers_camel_resupply +4.5,
interp_cannae_crush -2.1, rear_dissolves -1.8 (rank depth).

## 1. Pydna

**Root cause.** Two things, one hiding the other.
- The scenario had 30 circles of rocky ground scattered across the plain in front of the Roman line (y 2280-2600,
  a design guess in grading/pydna.md). The phalanx crossed them on the way in, so it met the Romans already
  disordered (cohesion 0.45-0.55, hedge half gone). The sources have the opposite order: the phalanx met the Romans
  compact and irresistible (Livy 44.41.6; "a dense barricade", Plut. Aem. 20.6), drove the first line back toward
  Mount Olocrus (Livy 44.40.8; Plut. 20.3), and only then, pressing on over the uneven ground, got its "clefts and
  intervals" (Plut. 20.4).
- No mechanism let the Romans into a disordered hedge. The breach in `deform` needs a line driven in past its
  depth with cohesion under 0.35. A phalanx whose files come apart as it moves is never "driven in". So the hedge
  only weakened in proportion (files_intact), and the per-man fight in front of the pikes decided the battle.
  The inflated Roman quality (0.65-0.8) won that fight in its place.

With P6 and the circles removed, and no gap mechanism, Macedon wins 4 of 4 (Pydna 76.5 -> 60.1). That is the masked
mechanism, as the geometry report predicted.

**Fix: `pike_gap_k` (combat.rs `pike_gap`).** A long-weapon front (reach gap over `reach_gap_m`) whose files
have come apart is entered through its gaps.
- The opening is the broken share of its files on the contact, (1 - files_intact(cohesion)), times the contact
  width. It is the same share by which the hedge already weakens.
- The enemy gets in when the opening is as wide as one of its own men needs to fight: its formation's file width.
  For Romans that is 3 ft of room (Polybius 18.30.6-8).
- Then the existing breach state applies: the hedge is off, the pike body fights as flanked, the long weapon is
  penalised at close quarters, and the breach shock is taken. This is "struck in the flank where the armour did
  not shield", "small daggers against long shields" (Plut. Aem. 20.5-6; Polybius 18.32.2-11; Livy 44.41.6-9).
- The breach consequences were factored out of `deform` into `open_breach`. Output is identical when the switch
  is off.
- The cause of the disorder is the existing ground cap on a moving body (movement.rs: 1 - disorder x
  rough_sens x 20 x (1.3 - 0.5 drill)). Polybius 18.31.5-7 says ditches, clefts, ridges and water courses suffice to
  break the formation.

**Ground.** The rocky circles were removed from the plain. The rocky foothill band (x 1500-3300, y 2860-3200, the
camp's foothills just behind the Roman front) stays, with a note citing the sources.

**How it plays now** (P6 + ground + gap, seeds 1-4):
- The phalanx arrives compact (cohesion 1.0) at about 15:42.
- It drives the legions back about 100-150 m into the foothill band.
- There its cohesion falls, the gaps open from about 16:15, and the phalanx breaks between 16:30 and 16:45.
- Local 4 seeds: Romans won 4 of 4 (with ground_dress) and 3 of 4 (gap alone); Pydna 77.6 against 76.5 before P6.

**Still wrong:**
- The gaps open 15-25 min later than the sources (pd1610 legions in among the phalanx: about 16:10).
- Roman losses are too high, 7-15% against about 100 dead (Livy 44.42). The front maniples rout under the
  intact hedge instead of falling back in order.
- Roman dead in the hedge fight and Roman routs before the gaps open are combat and morale calibration, not
  this mechanism.

**`ground_dress_k` (not adopted).** A body at rest re-dresses only up to its ground's cap (morale.rs regen).
Without it, Nicanor's phalanx halted on the rocky crest at Cynoscephalae went from 0.58 back to 0.95 cohesion in
20 minutes. Pod +3.2 with the bundle. It is not adopted because friend-overlap pair-ticks rose in the invariant
runs (seeds 1-2, 15 battles: 5 -> 12; Austerlitz s2 +4 at rally onset, Waterloo +1, Gaugamela +1). These are the
movement-stall class, perturbed by different cohesion at rest. Retest it after the movement fix.

## 2. Leuctra

**Root cause of the stall** (seeds 1 and 2; seed 3 hits the outer mora instead):
1. **The horse fight stands still between the two phalanxes.** The two Boeotian and two Lacedaemonian squadrons
   (100-125 m wide each) lock in melee at y 1555-1595, right across the column's path. They stay there 10-18
   minutes (13:02 to 13:17), with morale falling about 0.01 a minute. Xenophon has the Spartan horse "speedily
   worsted" and falling back on its own hoplites (Hell. 6.4.13). Lowering the Spartan horse's experience to 0.1
   (Xen. 6.4.11) does not shorten it.
2. **The column freezes in Charging behind its own horse.** Its run order (`enemy_near 150`) is met by the horse
   fight at 13:04. Its tactics then set act Charging, and it stands still at (1610, 1510) from 13:04 to 13:15 with a
   friendly squadron in melee 45 m ahead. The Spartiates do the same at (1598, 1630).
3. **The Sacred Band ends up in front of the Spartiates.** In seeds 2-4 the Band, ordered against lac_right, is
   drawn west into the Spartiates in front of the column (x 1634-1640), so the column meets the inner mora.

**Repro (not movement.rs; tactics charge or friend blocking):**
`battlesim run scenarios/leuctra.json --seed 1 --snap s.jsonl --snap-every 30`. At 13:04-13:15, "Theban hoplites
(column)" stays at (1610, 1510), act Charging, vel 0. "Boeotian horse 2" is in Melee at (1609, 1555) in its path.
A charging body blocked by a friend locked in melee neither moves, re-aims nor waits in Moving.

**Tried:**
- Run trigger `all[enemy_near 150, routed spartan_cav 0.5]` (Xen. 6.4.13). Contact in 2 of 4 seeds instead of 1;
  8 seeds 66.0 vs 65.2. Pod -1.7 for Leuctra, and the realism audit's face_pct at Leuctra 18.7 -> 30.4.
  **Not landed.**
- Sourced horse experience (Lacedaemonian 0.1, Xen. 6.4.11; Boeotian 0.8, Xen. 6.4.10): the column routed in 8
  of 8 seeds (its own beaten horse through it). Not landed.

**What remains:** cavalry-against-cavalry melee duration (it should be decided in minutes), and the charge freeze
behind a friend (tactics or movement owner).

## 3. Roman rank depth (Polybius 18.30.8)

- Polybius 18.30.8: each man must stand at least 3 ft from "the man next him and from those in front of and behind
  him". This is the same 3 ft space plus 3 ft interval that gives the 1.8 m file (18.30.6-9).
- Asclepiodotus 4.1: the open order is 4 cubits (6 ft) "in length and in depth".
- Vegetius 3.15: six feet between ranks.

All three put Roman open order at 1.8 m each way. `manipular` rank_d is now 1.8 m, cited in common.json.

Consequence: the 32-deep Cannae maniples (57.6 m deep) overlapped the next line. Principes moved from y 1335 to 1308
and triarii from 1290 to 1246, with hastati at 1370 (front edge kept). t = 0 overlaps are back to 0. Pod -0.6
(Cannae +4.5, Pydna -3.1, Zama -2.5). Invariants were unchanged on the five Roman battles.

## 4. Cynoscephalae (added scope)

**Root causes on the Roman right** (pursuit_report.md §3):
- **Nicanor's left was put in sarissa_phalanx at the camp** by its move order (`formation: sarissa_phalanx`). It
  marched 650 m formed, arrived formed, and held the elephants with the full hedge and cav_resist 0.9. Polybius
  18.24.8 and 18.25.1-7, and Livy 33.9.3-5, have it still coming over the ridge in column when the elephants and
  the Roman right struck.
- **The 8 elephants were one rigid 240 m body.** It touched only the most forward 16 m syntagma, so 0.5 of a beast
  was engaged.

**Fixes (scenario data):**
- The left moves in `march` order and starts to form only when the Romans come within 500 m (trigger distance
  [D]). It now forms on the rocky crest, slowly (form_ground_k).
- One body per beast (8 x 3 crew, same line and spacing).
- The existing charge test then does the work: march order has cav_resist 0.1, so elephants break the column
  heads before contact. In seed 3, 11 syntagmata broke before the elephants between 09:22 and 09:23. That is the
  sources' "the elephants alone".

No new foot-fear term was added. The break-before-contact test already carries the elephants' shock and terror
against a body by its formation's resistance, and the missing input was the formation. A fear term on formed foot
in melee would have no anchor.

**Result:**
- Cynoscephalae +3.8 on the pod. Locally the Romans win 1 of 4 (was 0 of 4).
- With `army_news` 1 on top: still 0-1 of 4. Pod -38.2 over the suite (Pharsalus -17.8, Pydna -8.7), so it is
  not adopted.

**Remaining cause:** the Roman army breaks first (09:41-10:08, 40-47% "lost or fleeing"). The Roman left (legio II,
the ala, the Aetolians) is routed by the doubled phalanx and the Thessalian horse, and its fugitives count before the
tribune's rear attack (triggered by the left's rout at about 09:23) can decide the right. That is the army-break
counting of a driven-back wing and the push of the 32-deep phalanx on legionaries (pressure 107 against 23),
which belong to the morale and combat calibration.

## Physical invariants and realism audit

- **Invariants** (`battlesim inv`, seeds 1-2, final defaults): Cynoscephalae, Pydna, Cannae and Leuctra 0. The
  pike_gap-only runs of Gaugamela, Hydaspes, Pydna, Cynoscephalae, Austerlitz and Waterloo match main (Waterloo 1/4).
  So no rise from the adopted set. ground_dress_k raised them, and it stays at 0.
- **Realism audit** (8 ancient battles, seeds 1-2, main vs final):
  - Better: holes 9.4 -> 7.9.
  - Worse: overlap 0.82 -> 1.27 (Cynoscephalae 0.25 -> 0.65), face_pct 185 -> 207 (Leuctra +12 is run noise, with
    no Leuctra change in the bundle; Cannae +4.6, Pydna +3.5), rout_thru 1.83 -> 2.13 (phalanxes now break and
    run), and blob 28.3 -> 30.5.
  - These are reported, not hidden. Most track more routs and fugitives in Pydna and Cynoscephalae, which the
    sources require. The Cynoscephalae overlap rise (march-order bodies forming on the crest) should be checked by
    the movement owner.

## Landing note and re-A/B on main 01953f7

The first landing commit (90043c1) was diffed against an origin/main that had moved to 01953f7, so it also
reverted the scenario-trigger commit. b1f481e restored it. The tree is now 01953f7 plus the phalanx changes only.

Re-A/B of the landed bundle against 01953f7 (4 seeds): **-22.1** over the real battles, inside the +-40 band.
- Cynoscephalae -3.2, Hydaspes -5.1, Pharsalus -5.0, Zama -5.2, Pydna -2.8, Cannae -0.6.
- On 58766c1 the same bundle was -1.2 (Cynoscephalae +3.8). The difference is likely Nicanor's form-up trigger:
  `enemy_near 500` was written for the old centroid measure, and 01953f7 adopted `near_gap` (the gap measure), so
  under near_gap the left forms earlier or later than intended. The trigger distance should be re-derived for
  near_gap.

Not done (added scope from the coordinator): elephant-against-cavalry at Hydaspes (horse fear, engaged width,
crews). Hydaspes -10.8 under near_gap is that masked mechanism. The Cynoscephalae one-body-per-beast change is
the same engaged-width fix applied as data; Hydaspes' elephants are still multi-beast bodies.

## Open items

- Pydna: Roman losses, and front maniples routing under an intact hedge instead of falling back (give_ground
  `held`). The gap timing is 15-25 min late.
- Leuctra: the cavalry melee duration; the charge freeze behind a friend; the Sacred Band's drift onto the
  Spartiates.
- Cynoscephalae: the Roman left's collapse and its weight in the army break.
- ground_dress_k: retest after the movement stall fix.
