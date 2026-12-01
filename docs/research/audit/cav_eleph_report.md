# Horse and elephant combat, Cynoscephalae push and trigger, the phalanx audit rise

Round 2, tag `ce_`. Area: combat.rs horse and elephant combat, and the scenario data of Leuctra, Hydaspes,
Cynoscephalae. Base for every A/B: main 5874eac. Pod suites are 4 seeds (threshold +-40 on the summed real-battle
delta; +-28 at 8). Audit: `realism_audit.py`, 15 battles x seeds 1-2 unless stated. Invariants: `battlesim inv`.

## Summary

| Item | Change | Pod (real battles) | Audit / invariants | Adopted |
|---|---|---|---|---|
| 3 push of deep phalanxes | `push_files_k` (combat.rs `melee_power`) | **+12.3** at 4 seeds (Hydaspes +4.0, Cynoscephalae +3.2, Pydna +2.7, Leuctra +2.0) | level outside elephant pairs (below); invariants 4 -> 0 | **yes, default 1** |
| 2 horses and elephants | `eleph_horse_k` (combat.rs `horse_shy`) | **+9.2** at 4 seeds (Hydaspes +4.6, Zama +4.4) | Zama overlap +0.3 / face +10 over 6 seeds: elephants standing on their own foot (movement exemption, repro below); level with that fixed | no, default 0 (masked by movement.rs) |
| 1 horse-against-horse melee | `cav_decide_k` (combat.rs `cav_decide`), `cav_melee_s` 60 | -10.0 at seeds 1-4, +0.8 at seeds 5-8 (mean -4.6, UNCLEAR at 8) | worse: overlap 9.7 -> 12.1, xcross 1.8 -> 4.6 | no, default 0 |
| 2 engaged width at Hydaspes | 85 one-beast bodies (data) | +3.4 | overlap far worse (elephants pile up: 94/snap in s2) | no (masked by movement.rs) |
| 3 Nicanor's form-up trigger | `gap 360` (rule 3) | Cynoscephalae **+6.7** | Cynoscephalae overlap 1.70 -> 3.17 over 4 seeds | no (masked by movement.rs) |
| 4 overlap rise after the phalanx bundle | traced | - | it is the one-body-per-beast elephants | repro for movement |

## 1. Cavalry against cavalry lasts too long (Leuctra)

**Root cause.** Nothing ends a horse fight except the morale drain the engine built for foot fronts (loss, push,
shock), and between two squadrons that lose 1-6 men in ten minutes that drain is slow. Leuctra seed 1 at the
defaults: the four squadrons lock at 13:01, the first gives way at 13:12, the last at 13:18 (losses 1-6 of 400-500).
`cav_cav_k` cannot help: it scales the blows, so it lengthens the fight.

**Sources on how cavalry fights ended.** One side turned at or soon after the shock; static melees between horse were
rare and short, and the loser fled and was pursued.
- Xenophon, Hell. 6.4.13: the Lacedaemonian horse was "speedily" worsted and fell back on its own hoplites.
- Xenophon, Hipparchicus 8 [M]: horse fights as charges, recoils and rallies.
- cavalry_charges.md 6: one side usually turns before impact; where both stay formed the melee lasts 30-90 s [E].
- Muir, Tactics and the Experience of Battle (1998), ch. on cavalry [M]; Nosworthy, Battle Tactics of Napoleon and his
  Enemies (1995) [M]: melees of a few minutes, the loser turns and the winner pursues.
- Nolan, Cavalry, its History and Tactics (1853) [M]: order and impetus decide.

**Mechanism (`cav_decide_k`).** While two mounted bodies (neither in flight) are in contact, the fight is decided at
the rate 1/`cav_melee_s` (60 s, the midpoint of 30-90 s). The side with the smaller melee pressure in the contact
(men engaged, quality, order, fatigue, morale state, mass, armour, charge impetus, slope) turns and flies (state
Routing, as a charge broken before contact), and rallies by the ordinary rally rule. The deterministic loser matches
the foot rule (`bout_luck` 0: the side behind on pressure loses the bout). A proportional draw (P = P_other / sum) was
tried first: at Hydaspes it let 450-man Indian bodies beat five Companion ilai in a row at 2.5:1 against. Pursuit is
left to the ordinary pursuit rule (an earlier version forced it). Debug: `BSIM_DEBUG_CAVDEC=1`.

**Effect.** Leuctra: the horse fight is over in 1-2 min (13:01-13:02, all seeds); Leuctra +9.0 (seeds 1-4), +9.1 (5-8).

**A/B.** Seeds 1-4 **-10.0**, seeds 5-8 **+0.8**. Pharsalus -12.2 / -14.3, Gaugamela -5.3 / +1.7, Cynoscephalae -2.7 /
+4.9, Zama +3.2 / +4.8.

**What the Pharsalus loss is (masked mechanism).** Caesar's horse now gives way at once (BC 3.93: "gave ground a
little", which is right). Pompey's 7,000 horse is then free, and when the six cohorts of the fourth line run out at it,
the infantry charge test treats the horse as a steady defender: "Six cohorts (4th line) N's charge falters short of
Pompeian horse", and cohorts break before the horse's charges (seed 2, 07:17-07:24). At the defaults the fourth line won
only because the Pompeian horse was still locked in its 8-minute melee with Caesar's horse, and "a body locked in
melee is not receiving a charge". BC 3.93 and Plut. Pomp. 71 have the cohorts charge a horse mass that was extending to
outflank, and the horse would not stand. What is missing is horse receiving a determined foot charge at the halt (the
horses turn rather than stand), i.e. the foot-against-horse charge test in `resolve_charges`. Caesar loses 4 of 4
local seeds with the switch on (1 of 4 without).

**Audit.** Worse (15 battles x 2): overlap 9.74 -> 12.1, xcross 1.83 -> 4.59 (Hydaspes s1 0.21 -> 2.62, Gaugamela s2
0.09 -> 0.52). Note: the binary changed once during this audit run (only the switched-on path), so it is indicative.

**Not adopted.** Behind `cav_decide_k` 0. Retest once horse at the halt meets a foot charge correctly.

**"Both drew off"** (the instruction's second outcome) is not modelled: the side behind on pressure always gives way.

## 2. Elephants against cavalry (Hydaspes)

**What happens now.** The five elephant bodies are 17 beasts each, 510 m wide and rigid. When launched (08:40-08:50)
they wheel and slide as one line: in seed 3 two groups strike the hypaspists, one in the rear with a group's width.
They rarely touch Alexander's horse (seeds 1-4: only seed 4, Companion ile 7, 44 snapshots). The Macedonian defeats
come from the hypaspists and phalanx taxeis routed by elephants on their flank and rear, and the Companions mauled
in front of the 2,000-man deep infantry blocks. When an elephant does charge horse, the break-before-contact test adds
+0.3 to the horse's chance to break, so the horses rout.

**Sources.**
- Horses will not face elephants: Arrian 5.10.2 and 5.11.4 (Alexander dared not put his horse across in face of them);
  Herodotus 1.80 (horses cannot bear the sight or smell of the camel).
- Alexander's cavalry fought for hours beside Porus' elephants without being broken by them (Arrian 5.16-17); the
  elephants were brought against it when it had driven the Indian horse back on them (5.17.3), and the foot dealt with
  the beasts (5.17.3-7: the mahouts shot down, the beasts wounded, cooped up, trampling their own).
- Horses that cannot get away break (Heraclea, Plut. Pyrrhus 17; Zama, Polybius 15.12).

**Mechanism (`eleph_horse_k`).** A cavalry body charged by an elephant, or in contact with one, draws off out of its
reach (evades ~200 m, the beast's charge run) when its horses can outrun the beast (unit run above the elephant's, not
blown), instead of breaking before it or standing in melee; the beast's charge on it ends. Horses that cannot outrun
it keep the old break test. The morale cost of the beasts' approach is the existing `horse_fear_k` drain (adopted).

**A/B.** +9.2 at 4 seeds: Hydaspes +4.6, Zama +4.4, Gaugamela +0.2.

**Audit.** Suite seeds 1-2 level (overlap 9.73 vs 9.74, xcross 1.84 vs 1.83, face_pct 685.5 vs 684.4, rout_thru
5.95 vs 5.53, holes 29.9 vs 31.2). Zama over 6 seeds: overlap 0.29 -> 0.56-0.89, face_pct 97.6 -> 107-115. Every added
overlap pair is "Elephants" standing on their own foot (seed 6: 105 snapshots of Elephants Idle on Veterans of Italy E).
With movement.rs treating elephants as friend obstacles (experiment below) the Zama overlap is level (s5 0.10 vs 0.11,
s6 0.04 vs 0.05). **Not adopted** under the gate; adopt after the movement fix.

**Engaged width (data, not adopted).** 85 one-beast bodies (as at Cynoscephalae) give Hydaspes +3.4, but per-beast
elephants pile up: seed 2, 15 beasts within 10 m at (3340, 2120), Idle from 09:50 to the end, 94 overlapping pairs a
snapshot. A narrower one-beast footprint (6 m, the beast's length) made it worse (Cynoscephalae s1 0.6 -> 2.8). Not
landed.

**Crews and escorts; effect on foot.** Not changed. Crew is the elephant body's `men` (4 per beast, Arrian has the
mahouts shot down); the escorts are Porus' infantry behind the intervals (Arrian 5.15.6). The effect on foot is the
existing break-before-contact test (shock x terror against formation resist) and melee; with the 510 m groups it acts
through a body's whole width, which is the engaged-width problem above. The outcome at Hydaspes (Indians win 2-3 of 4
local seeds at defaults) is not yet sourced-mechanism driven; the next step is the movement fix, then the one-beast data.

**Movement repro (for the movement owner).** movement.rs `clear_step_nb`, the `room` test: `matches!(e.kind,
Kind::Infantry | Kind::Cavalry)` and the same for `o`, so `Kind::Elephant` (and Chariot) bodies are never friend
obstacles and walk onto each other and onto their own foot. Repro: Hydaspes with `ind_eleph` as `count 85, men 4`
(one body per beast), seed 2, snaps every 60 s: from 09:20, 7-15 "Elephant" bodies within 10 m at (3020, 2110) and
(3340, 2120). Zama seed 6 with `eleph_horse_k 1`: "Elephants" Idle on "Veterans of Italy E". Adding Elephant to both
kind tests (and `|| o.kind == Kind::Elephant` to the `file_w < 2` test) cut the Hydaspes s2 overlap 94 -> 10; the rest
are beasts pushed together in melee.

## 3. Cynoscephalae

### Nicanor's form-up trigger

Rule of the triggers agent (triggers_report.md 2): (1) a source distance; (2) a researched general distance;
(3) the gap at which the authored centroid trigger fired. Polybius 18.24.8-25.3 and Livy 33.9.3-5 give no distance,
only that the Romans were upon the column before it formed, and no general distance applies to "forming line when the
enemy comes up". Rule 3: under near_gap 0 the centroid 500 fired at t = 2670 s with a rectangle gap of 362 m
(`BSIM_ORDLOG`, seeds 1 and 2), so **gap 360**; with it the order fires at 2680 s.

Pod: Cynoscephalae **+6.7**. Audit, Cynoscephalae seeds 1-4: overlap 1.70 -> 3.17, xcross 0.34 -> 0.69. The new pairs:
"Left phalanx (head)" syntagmata in march order crossing each other while deploying into line, 08:55-09:06, in every
seed (e.g. head 12/14 at (3195, 1517)/(3195, 1493), both Moving, march); and in seed 4 "Mercenary hoplites" 3 and 4 Idle
on each other from 09:46 to the end (the stall class). **Not adopted.** Repro: add `"gap": 360` to the `enemy_near`
of script entry 5 (to mac_left, formation sarissa_phalanx), run seeds 1-4. The derived value stands for when the
deploy movement is fixed.

### The 32-deep push

**Root cause.** The melee pressure multiplied the men in contact by the depth law, and "the men in contact" were the
formation's striking ranks: 5 in a sarissa phalanx (2.5 hoplites, 2 for maniples). Ranks 2-5 were counted once as
strikers and again in the depth law. Peltasts against hastati at Cynoscephalae: 57 against 30 on 14 m (seed 2); the
32-deep phalanx 107 against 23 on a triarii maniple (pursuit_report.md 3). Of that, the depth law itself gives only
2.10 (32 ranks) against 1.80 (16) and 1.41 (5): depth beyond 16 adds 17%, which is in line with the sources.

**Sources.**
- Polybius 18.29.2-30.4: the first five ranks' sarissas project and strike; the ranks behind them cannot use their
  pikes and "press forward with the weight of their bodies". The blows count five ranks; the push counts the files and
  their depth.
- Asclepiodotus 2 and Polybius 18.30: 16 the standard depth; the depth law in the engine (`depth_k` 0.5, `depth_n0` 4)
  already has diminishing returns.
- The othismos debate (Hanson, literal shove; Krentz and van Wees, staying power more than shove; Matthew, a compacted
  shove at the climax) does not change this: in both readings the rear ranks' weight is depth, not strikers.
- melee_dynamics.md 9: engaged men = files in contact x 2 fighting ranks.

**Fix (`push_files_k`).** For a push-depth formation on its front, the push counts the files in contact x 2 fighting
ranks (engaged x min(1, 2 / striking ranks)); the depth law carries every rank behind. Blows are unchanged. Formations
affected: sarissa_phalanx (5 -> 2), pike_stand (4), tercio (3), hoplite_phalanx and battalia (2.5). Others are 2 already.

**A/B.** **+12.3** at 4 seeds (`ce_pf3` vs `ce_b3`): Hydaspes +4.0, Cynoscephalae +3.2, Pydna +2.7, Leuctra +2.0,
Thermopylae +0.5, Gaugamela -0.1. Micro tests: interp_cannae_crush +1.5, second_front_phalanx -2.9,
thin_vs_deep_centre -1.8.

**Audit.** Suite seeds 1-2: overlap 9.74 -> 10.31, xcross 1.83 -> 1.91, face_pct 684 -> 666, rout_thru 5.53 -> 5.12,
holes 31.2 -> 32.5. The overlap rise is all at Cynoscephalae and all elephant pairs: counting the other pairs only,
Cynoscephalae falls 0.42 -> 0.26 (main's trigger, seeds 1-4) and 1.57 -> 0.85 (gap trigger, seeds 1-6). Pydna seeds 1-6 overlap 2.34 -> 1.93, xcross 1.12 -> 0.59. **Invariants** (7 phalanx battles x seeds
1-2): friend_ovl 4 -> 0 (Cynoscephalae s1), enemy_in 0. **Adopted, default 1.**

**The Roman left still collapses.** The push ratio peltasts:hastati is still ~2.7 (twice the files per metre, Polybius
18.29-30, is physical), so the left is driven back, as the sources have it. It dissolves because a driven maniple
cannot step back: its principes behind are in Attack mode, so `room_behind` is false, the loser is "cramped", push
disorder runs at the cramped rate and the maniple is breached (Legio II principes 9, triarii 8: breach 08:58, rout
09:00, seed 3). Historically maniples gave ground and the line behind took over through the intervals; that is the
relief owner's (command.rs relief, pursuit_report.md 2). Seed results with push_files at 4 local seeds: Romans 1-2 of 4
(0-1 before). The army-break counting of a driven-back wing is unchanged.

## 4. The audit rise after the phalanx bundle

Matrix at Cynoscephalae, seeds 1-4, overlap (mean per run): binary 01953f7 + old scenario 0.33; old binary + new
scenario 0.39-1.67 (seed 4 5.65); new binary + old scenario 0.29; new binary + new scenario 0.43; new binary + new
scenario with pike_gap_k 0: 0.36. So the rise is **the scenario data, the one-body-per-beast elephants**, not
pike_gap_k or the manipular rank depth.

By pair (seed 1): old scenario 46 of 61 overlaps are the 8-beast body on the Ala dextra hastati; new scenario 58
"Ala dextra hastati / Elephant", 37 "Elephant / Elephant", 23 Roman cavalry pairs, of 146. The cause is the movement
exemption above (Kind::Elephant is not a friend obstacle), which a rigid 240 m body hid and eight separate beasts
expose. Nicanor's march-order bodies add pairs only with the later (gap 360) trigger.

face_pct and rout_thru: Cynoscephalae face_pct is 31-42% in every arm, with no direction; rout_thru tracks the number
of routs (the phalanx report's reading).

**Repro (movement owner):** see item 2. On main: `battlesim run scenarios/cynoscephalae.json --seed 1 --snap s.jsonl
--snap-every 60`; Elephant bodies overlap each other and the Ala dextra hastati from ~09:20 (37 and 58 pair-snapshots).

## Files
- combat.rs: `cav_decide`, `horse_shy` (melee and charge paths), `push_files_k` in `melee_power`.
- tuning.rs: `cav_decide_k` 0, `cav_melee_s` 60, `eleph_horse_k` 0, `push_files_k` 1.
- lib.rs: `BSIM_DEBUG_CAVDEC`.

## Open
- Adopt `eleph_horse_k` and the Hydaspes one-beast data after movement.rs treats elephants as friend obstacles.
- Horse at the halt receiving a determined foot charge (Pharsalus fourth line), then retest `cav_decide_k`.
- Cynoscephalae Nicanor gap 360 after the march-order deploy crossing and the idle stall are fixed.
- Roman maniples driven back are "cramped" by their own advancing supports (relief owner).
- Quotes marked [M] (Hipparchicus 8, Muir, Nosworthy, Nolan) are from memory and must be checked.
