# The rhythm of assault and recovery: when a face-to-face line is relieved (`respite_k`, lull_, 2026-12-05)

Base: main b4740a1. Local runs only (the pod is down), `/tmp/claude-0/one.sh nice -n 10`.

## 1. The question and the three deep passes

Three deep passes reached the same place. Hastings (circ_hastings_report.md, Deep pass 2): the fyrd wall breaks
at ~20% loss after 60-90 min of contact, against 7-8 hours in the sources; the loss drain (~0.03 morale per 1%
lost) is never offset because a body in a bout's lull or at the safety distance still counts as "at close"
(contact_rec_k 3, `blow_only`). Cowpens (circ_cowpens_report.md, Deep pass): companies rout at 25-30% loss under
concentrated fire. Leuctra: the allies are routed by the standing army drain (circ_leuctra_report.md 11.4, 12).

What the record says about a line attacked in waves, and the four things to settle:
(a) when a body counts as relieved; (b) the recovery rate in a true lull; (c) whether a fresh enemy body taking over
the same frontage resets anything; (d) whether the bout-end rate in an even fight is right.

## 2. Sources

- **Sabin, "The Face of Roman Battle", JRS 90 (2000)**, read in full from an OCR of the JSTOR scan [V]
  (melee_bouts_lulls.md pass 2 has the duration and casualty passages):
  - p. 14: the default state of two lines is "a small separation of the two lines so that they could exchange
    insults and missile fire but were not quite close enough for hand-to-hand duelling"; "the lines did
    sporadically come into contact ... for a brief and localized flurry of hand-to-hand combat. The flurry of
    combat would end when one side got the worst of the exchange, and its troops would step back to re-impose the
    'safety distance'".
  - p. 15: the break comes from "the breaching of their line, a psychological shock such as the death of the
    general, or the sheer accumulation of casualties and fatigue".
  - p. 16: "If such flurries of sword fighting were not quickly decisive, then sheer physical and nervous
    exhaustion, coupled with the killing or wounding of the key junior leaders ... would lead the two sides to
    separate back to the default stand-off"; when troops were packed or taken in flank and rear, this removed
    "their ability to re-establish the 'safety distance' and so to recover their cohesion and fighting
    effectiveness".
  - p. 12 (Goldsworthy, *The Roman Army at War*, as summarised): drawn-out melees "punctuated by lulls, during which
    the two sides would draw back a little from one another in order to catch their breath and replace wounded
    front-rankers"; Appian BC 3.68 (Forum Gallorum), a mutual pause to draw breath "as in gymnastic games".
    Goldsworthy's own text was not re-read [S via Sabin].
- **du Picq, *Battle Studies*** (Gutenberg #7294, local text) [V]: Part One ch. III, "that mutual weariness which
  brings about, with tacit accord, falling back for a breathing spell on both sides in order again to take up the
  battle"; the Combat of the Thirty, "a halt, a rest in the combat, when the two parties became exhausted".
- **Hastings**: William of Poitiers II.17-21 [V, via circ_hastings_report.md]: the Normans attack "with sallies and
  different movements", the English endure "as though fixed to the earth"; the Bretons turn, the duke rallies them,
  "thus strengthened they attacked more vehemently"; two feigned flights. The wall was assaulted in waves with
  pauses in which the attackers drew off and re-formed; no source gives the length of a pause.
- Not read in this pass: Muir, *Tactics and the Experience of Battle*; Nosworthy; Keegan, *The Face of Battle*
  (Waterloo squares between cavalry charges). Nothing below rests on them.

## 3. Answers

**(a) Relieved = no blows, not distance.** Sabin places the recovery at the safety distance itself, a few yards
off (p. 16): stepping back to it is what lets the men recover; losing it (packed, flank, rear) is what kills. So a
body is relieved by the blows it stops taking, not by how far off the enemy stands. The engine measured it by
distance: `at_close` = in contact, in a lull, or a formed enemy within 2 x bout_step_m (16 m). In the respite rule a
tick counts as rest in the share of it in which no melee pair strikes the body (`blow_duty`: 1 in hand contact, 0
in a bout's lull or standing off; 1 - standoff_duty under safety_k), and not while it is being pushed back.

**(b) The rate in a lull: the engine's own recovery, no new number.** No source gives a rate (melee_bouts_lulls.md:
"lull length: not found"; morale_dynamics.md Q4: recovery from relief, leaders and counter-attack, not from time
alone; m_recover is [U] in rates_audit.md M21). Two forms were tried: (1) the ordinary recovery the engine already
applies to the fear terms (m_recover quartered while in contact or under fire, leader aura, support, formation)
also offsets the blow terms in the respite; (2) the blow terms close toward the target only at the face-to-face
gap-closing rate (rec_k0 x ... x rec_contact 0.3, morale_cohesion.md 7/9.1). (2) is "breathe, not forget"; (1)
treats the lull as the respite Sabin describes.

**(c) A fresh body on the same frontage gives no rest.** The respite is the defender's own tick count: a relief
that comes on without a pause leaves no tick free of blows. Sabin p. 7 [V]: the multiple-line system existed "to allow fresh troops to
replace or reinforce tired ones in the front line itself" (Livy 8.8; Caesar BC 1.45-6, 3.94), and "this advantage of
having fresh men fighting tired ones" is the relieving side's; nothing in the sources gives the defender a rest from the enemy's
rotation.

**(d) The bout end in an even fight: right in form.** The engine ends a bout two ways: the loser of the push steps
back (rate bout_end_k x push magnitude: Sabin p. 14, the side that "got the worst of the exchange"), and a mutual
exhaustion pulse when both fronts are spent and the push is near even (lull_fatigue 0.75, push < 0.3: Sabin p. 16,
du Picq's "mutual weariness", Appian BC 3.68). That is the sources' structure. Measured at Hastings seed 1, bouts
end often enough: a fyrd body's lulls are 25-40% of its contact time (W1: 51 min of blows, 21 min of lulls; 14
bout ends, 5 lost). The fault is not that even fights never pause; it is that the pauses gave nothing back. The
thresholds (0.75, 90 s, 8 m) remain [U]. A fresh attacker against a spent defender gets no mutual pulse, and by the
sources should not: the tired side loses the push and steps back.

## 4. The trace (Hastings seed 1, base, `BSIM_DEBUG_LULL`)

Per fyrd body from first contact to rout (minutes in each state / morale change in it; M blows, L lull, N enemy
within 16 m, F under fire, Q quiet):

| body | loss | morale | min M/L/N/F/Q | dmorale M/L/N/F/Q |
|---|---|---|---|---|
| W1 | 17% | 0.90 -> 0.22 | 51/21/2/0/0 | -0.47/-0.19/-0.01/0/0 |
| W2 | 13% | 0.90 -> 0.26 | 70/24/11/0/6 | -0.35/-0.09/-0.01/0/-0.20 |
| E2 | 30% | 0.89 -> 0.23 | 61/13/3/1/21 | -0.80/-0.07/0/-0.01/+0.22 |
| E6 | 26% | 0.89 -> 0.23 | 52/35/0/0/0 | -0.48/-0.19/0/0/0 |

- Morale falls in the lulls as in the blows (W1: 0.009/min in either): the loss term (a 5-min average of the loss
  rate) runs on and nothing is recovered at close.
- In a lull the lines stand 1.5-2.5 m apart (the loser steps back 2-3 m, not bout_step_m's 8 m) and the attacker is
  already "Charging" again before the lull ends; the gap is a pause, not a stand-off.
- Quiet spells out of 16 m recover normally (E2 0.68 -> 0.89 in 20 min, 11:00-11:20).
- Not every rout is attrition: E2's end is a knights' fight (0.78 -> 0.24 in 5 min, 80 men lost).

With respite_k 1 (seed 1): the lulls now give back (W1 -0.19 -> +0.26 over its lulls, E6 -0.19 -> +0.08), but
the blows still take 0.7-0.9 over 60-75 min, so the bodies last 10-30 min longer and lose more men (16-28%).
With respite_k 1 + safety_k 1: the wall bodies sit at their cap (0.894) from 10:00 to 11:20; what breaks them then
is not attrition: the side's standing army drain (m_army_drain x demoralization, 0.016/min after the east-wing
bodies break before the Flemish knights' charges), the loss of their leader's aura (recovery 0.032 -> 0.009/min) and
the knights' charges (`broke_before_contact`); the English army breaks 11:44.

Pharsalus seed 1, Caesar's centre first line, base vs respite_k 1: blows 38-63 min -> 97-140 min, losses 18-25% ->
24-42%: both lines stand longer (du Picq: Pharsalus "some four hours", "up to noon").

Cowpens seed 1, 7th Foot companies: 4-8 min within 16 m of the enemy, 2-7 min in contact before routing at 25-42%
loss under fire. The respite cannot apply and does not change them; their break (25-40% for Napoleonic units,
morale_cohesion.md 2) is in the sourced band; the deep pass's cause (the company following the militia across
Howard's front and shot in flank) is a movement item.

Leuctra: the allies' standing drain is the army level after the break (circ_leuctra_report.md 11.4, 12;
`break_news_k`), not a lull; it is not touched here.

## 5. The mechanism (`respite_k`, landed at 0)

tuning.rs `respite_k`; world.rs `blow_duty` (reset each tick, sim.rs); combat.rs melee_pair sets it (1, or
standoff_duty under safety_k) only when respite_k > 0; morale.rs: under `blow_only`, `respite = 1 - blow_duty`
when not pushed; respite_k 1 blends the blow-only update with the ordinary one by that share; respite_k 2 adds the
gap-closing term in that share. `BSIM_DEBUG_LULL=<name prefix>` prints the per-tick state used above.
Byte-identical at 0: `battlesim eval` 15 battles x seeds 1-4 `--json` cmp against b4740a1.

## 6. Results

8 seeds (seeds 1-8, same chunking), battle fidelity:

| battle | base | respite_k 1 | respite_k 2 |
|---|---|---|---|
| Hastings | 63.2 (nm 5/8, break 11:17) | 62.7 (nm 3/8, break never) | 62.7 (break 11:01) |
| Cowpens | 71.0 | 72.8 | 70.0 |
| Leuctra | 76.6 | 74.9 (Spartans 2/8) | 74.7 |
| Waterloo | 81.1 | 80.1 | 81.9 |
| Pharsalus | 83.2 | 84.9 | 84.3 |
| Marathon | 85.0 | 85.1 | 84.1 |
| sum | | +0.4 | -2.4 |

Hastings combinations (8 seeds): safety_k + respite_k 1 63.5 (nm 6/8, break 11:57, William lives 6/8); + 2 63.6
(11:05); respite_k 1 + hold_station_k + helpless_geo_k 62.2 (11:51); all four 62.0 (break never, 4/4); hold_station_k
+ helpless_geo_k 63.4 (12:03). None moves Hastings beyond 8-seed noise: once attrition no longer breaks the wall,
the army drain, the knights' charges and William's hazard do.

### Gate: respite_k 1, 15 battles x 24 seeds (local, seeds 1-24 in six 4-seed chunks, battle fidelity averaged over chunks)

```
agincourt        82.8 ->   80.7 (-2.1) chunks 6
austerlitz       76.7 ->   77.4 (+0.7) chunks 6
cannae           77.1 ->   78.2 (+1.1) chunks 6
cowpens          71.7 ->   70.7 (-1.0) chunks 6
cynoscephalae    77.2 ->   77.7 (+0.5) chunks 6
gaugamela        82.1 ->   82.2 (+0.2) chunks 6
hastings         62.8 ->   62.2 (-0.6) chunks 6
hydaspes         74.6 ->   75.9 (+1.4) chunks 6
leuctra          73.8 ->   72.0 (-1.9) chunks 6
marathon         84.4 ->   84.9 (+0.5) chunks 6
pharsalus        82.8 ->   84.3 (+1.5) chunks 6
pydna            87.2 ->   87.1 (-0.1) chunks 6
thermopylae      78.6 ->   77.1 (-1.4) chunks 6
waterloo         80.3 ->   81.0 (+0.8) chunks 6
zama             80.3 ->   75.3 (-5.0) chunks 6
sum -5.6
```
Not WORSE (threshold +-16). Wall 19:18-19:58 (41 min), each chunk (base + variant, 15 x 4) 357-382 s of run.
The losses are the mechanism's direct effect: lines hold longer. Zama: the Carthaginian break moves later (09:57 ->
10:41, chunk 0: car_breaks); Leuctra: the Spartans win more often and the fight reaches the camp (k_no_camp_fight,
spartan_army_breaks); Agincourt: the French break later (11:59 -> 12:17); Thermopylae: Leonidas is not killed.

Hastings 24 seeds (seeds 1-24, single eval): respite_k 1 + hold_station_k + helpless_geo_k 63.1, English 11 / Normans
13, English break median **14:57** (base 11:04); hold_station_k + helpless_geo_k alone 63.9, 7/17, 12:31, William lives
70.8%. With the wall holding into the afternoon, William dies in 14 of 24 (lives 41.7%).

`battlesim inv` with respite_k 1, 15 battles x seeds 1-4: 0 violations in 60 runs.

What the chunk JSONs show (no further runs): Thermopylae's -1.4 is not Leonidas (killed in 1 of 6 chunks' medians in
the base, 2 of 6 with the switch); the Greeks lose 0.31 against 0.33 and the Persians 0.086 against 0.064 (p50):
the rearguard recovers between bouts and kills more. Zama: Roman losses p50 0.060 -> 0.104; the hastati stand further
back at 08:30 (y ~1790-1890 against 1875-1950); the Carthaginian break comes later in 4 of 6 chunks: the
mercenaries and citizens recover between bouts and the hastati lose more ground. The attackers there charge in again
at the end of every lull; that is what lull_hold_k addresses.

### William's hazard over a long fight (seed 1, respite_k 1 + hold_station_k + helpless_geo_k)

Killed 12:18 after three horses killed under him (10:40, 10:50, 11:05) and a wound (11:31). The summed hazard
(BSIM_DEBUG_LEADER) reaches 1.17 by 12:18, ~0.2-0.3 per half hour from 10:00, 95% of it in melee with knight bodies
in state Steady (the household's s_hold share). Per unit of the loss share of the body he is with, the hazard is
0.5-0.85, below the law's own calibration (-ln(1 - 4/58) / 0.05 = 1.43 per unit loss share at the winners' 5% dead):
the per-battle calibration is not too high. What drives it is exposure: chief_post_k puts him with the mounted bodies
of his post, and he is with six knight bodies in turn (first echelon 5, 1, 2; second echelon 3, 4; one foot body),
each losing 25-39% by noon (summed loss share 1.27 bodies). So the fault is not taken as a calibration change; the
open questions are the knights' losses against the wall by noon and whether a commander follows each fresh body into
contact.

### The stand-off in the lull (`lull_hold_k`)

In a lull the attacker was "Charging" again inside its own lull (decide_attack: d < charge distance), so the lines
stood 1.5-2.5 m apart. With lull_hold_k 1, foot in its lull and out of hand contact stands (Act::Lull) where its
step back left it (Sabin p. 14: stepping back "to re-impose the 'safety distance' while brandishing their weapons to
deter immediate enemy pursuit"): Hastings s1, Breton infantry 2's distance to the enemy in its lulls p50 2.2 -> 7.7 m
(bout_step_m 8). 4 seeds with respite_k 1: Hastings 63.9 -> 60.2, Zama 71.4 -> 79.6, Thermopylae 75.2 -> 75.8.

### respite_k 1 + lull_hold_k 1 on main 2493b17 (lattice_k 3, sup_line_k, obj_taken_k on)

`battlesim inv` 15 battles x seeds 1-4: 0 violations (60 runs).

Formation audit (seeds 1-2, 120 s snaps): FAR fault share 0.123 -> 0.121, CLUTTERED 0.060 -> 0.057, MISFACED 0.023
-> 0.025: no worse. Realism audit (same snaps; `--cells` gives the same totals): face3 293 -> 285 and rout_thru
0.17 -> 0.04 better; overlap 152 -> 162, all of it Cannae (25.0 / 18.3 -> 30.4 / 35.7 by seed; the Roman mass holds
longer; inv by cells is 0 in both, and Cannae's holes fall 6.7 / 2.1 -> 3.9 / 3.8); xcross 30 -> 35 (Pydna +1.7,
Cannae +1.2); holes 18.7 -> 20.1 (Hastings, Pharsalus, Zama ~+0.7 each, with seed-to-seed swings as large);
idle_off 4.6 -> 6.2.

Gate, 15 battles x 24 seeds (local, six 4-seed chunks, base and variant each one lock hold per 15-battle chunk;
battle fidelity averaged over chunks):

```
agincourt        83.3 ->   76.9 (-6.4) chunks 6
austerlitz       76.9 ->   77.3 (+0.4) chunks 6
cannae           75.3 ->   76.9 (+1.6) chunks 6
cowpens          68.2 ->   73.4 (+5.2) chunks 6
cynoscephalae    79.5 ->   81.0 (+1.5) chunks 6
gaugamela        83.0 ->   82.4 (-0.6) chunks 6
hastings         66.4 ->   66.2 (-0.2) chunks 6
hydaspes         75.3 ->   73.5 (-1.8) chunks 6
leuctra          74.0 ->   71.4 (-2.5) chunks 6
marathon         84.3 ->   85.5 (+1.2) chunks 6
pharsalus        84.4 ->   85.5 (+1.2) chunks 6
pydna            83.2 ->   83.8 (+0.6) chunks 6
thermopylae      86.6 ->   86.8 (+0.2) chunks 6
waterloo         81.9 ->   81.9 (-0.1) chunks 6
zama             80.0 ->   78.0 (-2.0) chunks 6
sum -1.7
```
Not WORSE (threshold +-16). Wall 22:02-00:20, chunk holds 325-400 s (lattice on). **Not flipped**: the realism
audit is mixed (above), Agincourt falls 6.4 (the French break later: 12:08-13:32 against 11:31-12:32 in the chunk
medians; English losses up), and Hastings, the target, does not rise (-0.2). Flip parked:
/tmp/claude-0/dpm/lull_flip_respite_lullhold.patch.

Why Hastings does not rise on this main: in the base the wall already holds (en_breaks "never" in all six chunk
medians, after sup_line_k, obj_taken_k and the lattice). What loses its points now is the Norman side: the Normans win
the chunk medians 5/6 in the base and 2/6 with the switches, the dead are far below the bands on both sides (Normans
5-7% against 10-30%, English 3-31% against 38-70%), and Harold is never killed. The knights' fight at the wall is a
cycle of refusals and short melees (133 refusals by 12:18 in seed 1: 96 swirl and fall back, 37 come on at a walk;
a horse body in a static melee with formed foot recoils at 0.25 per 10 s), so little killing either way.


## 7. Open

1. Hastings after the respite: the side's standing army drain before the break (`break_news_k` 2, morale owners),
   the fyrd breaking before the knights' charges, and William's exposure (above: not a calibration fault).
2. The stand-off: `lull_hold_k` (above) makes it; its gate with respite_k is next.
3. physio's FIGHT_WORK_SHARE (2/3 of contact time exchanging blows) and the lulls (25-40% of contact time without
   blows) both take pauses out: a consistency item for whoever owns melee_burst_k.
4. Cowpens is not this cause: its companies spend 4-8 min within 16 m and break under fire at 25-42% loss, in the
   Napoleonic 25-40% band.
