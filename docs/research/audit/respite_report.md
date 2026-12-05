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

Gate (15 x 24 local, respite_k 1): running at landing time; results in the flip commit.

## 7. Open

1. Hastings after the respite: the side's standing army drain before the break (`break_news_k` 2, morale owners),
   the fyrd breaking before the knights' charges, and William's hazard. The hazard (chief_shield_k) is a per-casualty
   law from winners' 4/58 C-in-C deaths at ~5% dead; the Normans lose 18-21% here, so his death in 2-3 of 8 seeds is
   what that law gives a victor of a battle this bloody, not evidence that the per-battle calibration is wrong.
   Not taken.
2. The stand-off is not a stand-off: in a lull the lines are 1.5-2.5 m apart and the attacker charges again when it
   ends. Sabin's "few yards" is bout_step_m 8 m, which the loser's step back does not reach (bend_step / room).
3. physio's FIGHT_WORK_SHARE (2/3 of contact time exchanging blows) and the lulls (25-40% of contact time without
   blows) both take pauses out: a consistency item for whoever owns melee_burst_k.
