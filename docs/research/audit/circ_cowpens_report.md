# Cowpens circumstances as sourced inputs

Scenario: `scenarios/cowpens.json`. Brief: battle circumstances (state of the troops, conditions,
formations) as sourced inputs, the outcome left to emerge. Data only; no engine change.

Primary source read this session: Banastre Tarleton, *A History of the Campaigns of 1780 and 1781* (London
1787), pp. 211-220 (archive.org `historyofcampaig00tarl`, full text) [V]. Load weights: Maj. G. Tylden, "The
Accoutrements of the British Infantryman, 1640 to 1940", *JSAHR* 47 no. 189 (1969), transcription on
regimentalrogue.com [V]. Everything else is from the conduct doc (NPS, JAR, Wikipedia after Babits) [S].

## Circumstances found and how each stands

| # | Circumstance | Source | In the scenario before | Action |
|---|---|---|---|---|
| 1 | The British infantry dropped everything but arms and ammunition before forming | Tarleton p. 216 [V]: 'desired the British infantry to disencumber themselves of every thing, except their arms and ammunition' (baggage left at the camp, p. 214) | library marching loads: awi_redcoat 27 kg, highlander 26 kg | **scenario-local types `awi_redcoat_stripped`, `highlander_stripped`, load 7.3 kg** (below), for the front line and the 71st |
| 2 | 71st in reserve 150 yd behind the line, a little left of the 7th | Tarleton p. 216 [V] | y 1660, 200 m behind (unsourced) | **y 1597 (137 m)**; keyframe `dp_71st_reserve` (setup aspect, weight 0) moved with it |
| 3 | The 7th Foot 'chiefly recruits'; some of them fired without orders during the advance | Tarleton pp. 212, 216 [V] | experience 0.15, quality 0.55, uncited | value kept, citation added in a group `note` |
| 4 | Night march: pickets called in and march at 3 a.m., 'exceedingly slow' in the dark over ground 'broken, and much intersected by creeks and ravines' | Tarleton pp. 214-215 [V]; 02:00 rouse (NPS) [S] | army `rest` 0.3 | kept; see 5 |
| 5 | Food: the British camp of the 16th was Morgan's old one, which 'afforded plenty of provisions, which they had left behind them, half cooked' | Tarleton p. 214 [V] | `rest` 0.3 read as 'little rest or food' (conduct doc 6) | not changed: the British were fed that evening, which argues against the 'hungry' half of the scale, but they had also marched through the night of the 15th (p. 213 [V]) and slept four or five hours; no source sizes it. Recorded as a conflict with the conduct doc's 'little food' |
| 6 | Militia ordered to give two volleys and retire round the left | Morgan's plan (NPS, Wikipedia) [S] | encoded: `volleys_then_retire: 2`, `retire_to` behind the American left | none |
| 7 | The Broad River about six miles from the American left, running parallel to their rear | Tarleton p. 215 [V] (his guides); Morgan's choice to stand (NPS) [S] | not on the map; militia `motivation` 0.3 [C] | not changed: the river is off the field and the engine has no line-of-retreat term; Morgan's often-quoted reasoning (Johnson 1822) not read |
| 8 | 'Bitterly cold', clear dawn | NPS [S] | temp 2 C [C], ground_wet 0.2 | none |
| 9 | Sunrise | computed (NOAA algorithm) for 35.14 N, 81.82 W, 17 Jan 1781: 06:57 apparent solar time, 07:08 local mean time; sunset 17:03 / 17:14 | 07:15 / 17:30 | not changed: the scenario's clock (start 06:45, misread order 07:45) is the secondary sources' and its convention is unknown; recorded |
| 10 | Washington's dragoons, Legion cavalry's refusal, Howard's misread order | Tarleton pp. 216-218 [V] confirms the cavalry 'drove back by the fire of the reserve, and by a charge of Colonel Washington's cavalry', the 'unexpected fire' from Americans 'who came about as they were retreating', and 'above two hundred dragoons forsook their leader' | scripted orders | none (events, not inputs) |

## The load derivation

Tylden's 1762 weighing of a grenadier of a Royal regiment in North America: 23 lb 12 oz without clothing, of
which the full knapsack 7 lb 10 oz and the firelock with sling 11 lb. Arms, accoutrements and ammunition
without the knapsack: 23 lb 12 oz − 7 lb 10 oz = 16 lb 2 oz = 7.3 kg. The library's 27 kg is a marching load
(the Waterloo figure in params/energy_cost_locomotion.md). The coat stays on, so the type's clothing
insulation `clo` 1.15 is kept explicitly; the physiology would otherwise derive it from the load
(0.5 + 0.03 x load). Everything else is copied from the library types.

## Results

`battlesim eval scenarios/cowpens.json`, on origin/main 86a506b (breach_once_k):

| | before | after |
|---|---|---|
| battle fidelity, 48 seeds | 73.2 | 72.6 (noise) |
| battle fidelity, 16 seeds | 73.1 | 73.8 (noise) |
| winners, 48 seeds | us 47, br 1 | us 46, br 2 |
| British loss p50 (incl. fugitives) | 61% | 72% |

Before the rebase (c7f699c), 48 seeds: 73.4 -> 72.8; the 71st's position alone 73.4 -> 73.5, the load alone
the rest. Checkpoint shifts at 48 seeds (c7f699c): the British line now reaches Howard more often
(`dp_brline_on_howard` close 0.13 -> 0.19, `k_line_howard` 0.54 -> 0.60, `k_bayonet` 0.55 -> 0.60,
`howard_contact` 0.92 -> 0.95), which is Tarleton's 'the British approached the continentals. The fire on
both sides was well supported'; against that, British killed 0.146 -> 0.167 (band 0.08-0.11), Howard holds
0.97 -> 0.94 and the Washington and militia keyframes drift. `battlesim inv` seeds 1-4: all 0. Realism
audit (4 seeds, 60 s snaps): face3 1.54 -> 2.33, holes 0.81 -> 0.77, spread 24.2 -> 20.0, no drift.

## Still missing

- The early piecemeal breaks of British companies under the rifle and militia fire before the line closes
  (a 7th Foot company routs at 07:07 in seed 1), against Tarleton's 'the militia, after a short contest, were
  dislodged, and the British approached the continentals'. Candidates: the rifle screen's `fire_range` 140 m
  [C] and its two volleys (JAR: once [S]); not changed without a primary source.
- The British killed share stays above band (0.14-0.18 vs 0.08-0.11) and captured below it (0.21 vs
  0.45-0.60): the end of the battle is a pursuit/surrender question, not an input.
- `rest` 0.3 for the British: fed on the 16th (Tarleton p. 214) but short of sleep two nights running; no
  quantity.
- The scenario's clock convention (see 9) and the off-map Broad River (7).

## Phase-by-phase pass (dp_, 2026-12-02)

Base: origin/main after 402b61d. The phase sequence below is Tarleton's own (1787, pp. 215-217, archive.org
`historyofcampaig00tarl` full text, re-read [V]). Clock times come from the conduct doc (sunrise; ~07:45 for the
misread order; ~08:00 for the end).

| Phase | History | Sim (16 seeds, seeds 1-8 traced) | Match? |
|---|---|---|---|
| P1 at dawn: the Legion dragoons drive in the front screen | p. 215: 'He ordered the legion dragoons to drive in the militia parties who covered the front, that General Morgan's disposition might be conveniently and distinctly inspected' | No dragoon goes at the riflemen. The flank troops only move to the line's flanks at 06:55 (`k_dragoons_rifles` 0%, first contact 07:33) | no (first divergence by time) |
| P2 the line forms, light and Legion infantry 300 yd from the militia first, then the 7th, dragoons on each flank, the 71st 150 yd back | p. 216 | The line starts formed at y 1460 and advances at 06:55 (`dp_brline_formed` 0.65); the 71st stands 150 yd back (1.00) | partly: no halt at 300 yd |
| **P3 the front line advances 'at open files'. 'The militia, after a short contest, were dislodged, and the British approached the continentals'** | p. 216 | **First divergence that drives the outcome.** The British line, using the `british_awi_rush` doctrine (one volley, then the bayonet), charges the militia at 07:02-07:03 from about 80 m. Militia battalions that have not yet fired both of their `volleys_then_retire` volleys are caught in melee and stay there. British-militia contact runs 60-250 body-minutes in 7 of 8 seeds (seed 1: 147), against 2-53 for British-Howard. In seed 1 the militia drive back a 7th Foot company and the light infantry (07:08-07:18), the British line falls back from y 1000 to 1273, and it reaches Howard only at 07:36 (`dp_brline_on_howard` 0.17, `dp_militia_retired_left` 0.24) | no |
| P3b the British right-flank cavalry charges the American left and is driven back by the reserve's fire and Washington | p. 216 | `k_washington_dragoons` 0.56, `drag_r_routed` 0.97 | partly |
| P4 the line and the Continentals in an even fight; the 71st passes the 7th's left; the cavalry reserve inclines left | p. 217 | The 71st engages Howard in 6 of 8 seeds from 07:30-07:35 (`k_71st_right` 0.49) | partly (timing follows P3) |
| P5 the Continentals give ground; the British rush on; an 'unexpected fire' from men 'who came about as they were retreating'; panic, general flight; the cavalry will not charge | p. 217 | British break, median 07:45 (`br_breaks` 1.00); `k_bayonet` 0.65; `k_legion_refused` 0.98 | yes (outcome); the route to it differs (P3) |

16 seeds: historical fidelity score 67.0, battle fidelity 73.8, winners us 16 of 16.

### Tried and not adopted

- **P1 drive-in as an order.** At 06:45 the Legion dragoons (`drag_l`, `legion_cav`) attack the rifle screen, and
  the reserve rides back to its place at 06:52 (Tarleton p. 215-216 [V]). 16 seeds: 67.0 -> 63.4, us 16 -> 15.
  `k_dragoons_rifles` 0% -> 100%, but the attack breaks up the riflemen, so they no longer fire on the advancing
  line (`k_rifles_fire` 1.00 -> 0.45), and the whole sequence shifts (`howard_contact` 0.96 -> 0.84, `k_bayonet`
  0.65 -> 0.41). Tarleton's 'drive in' means pushing a screen back so the position can be seen, not destroying it,
  and NPS has the same riflemen firing on the advance afterwards. An `attack` order cannot express that, so the
  change is not adopted.

### Why P3 diverges (open; not an input)

The militia's sourced plan (two volleys, then retire round the left; NPS, Morgan [S]) is encoded as
`volleys_then_retire: 2`. The engine retires a body only once it has fired its n volleys
(`tactics.rs`, volleys-then-retire). The militia open fire at about 170 m, and the British close at a quick pace with
one volley and the bayonet (Spring, the doctrine's source). So a battalion that has fired once is caught in melee and
cannot leave. It then holds a bayonet fight with musket-armed militia without bayonets (`militia` reach 1.2 m) for
up to 20 min. Two mechanisms are missing, and neither is an input:
1. a body under orders to fire and fall back gives way before a bayonet charge it was never meant to meet (the
   'short contest');
2. men without bayonets do not stand in a bayonet fight for many minutes (cf. `held_off` and `reach_gap_m`, which
   are for horse).
Both belong to the command and melee owners; no switch was attempted here. Morgan's 'killing distance' for the
militia's fire (conduct doc 4.3: 50 yd, [S]) would only shorten the range further and cannot by itself give two
volleys before contact. `battlesim inv` was not rerun: no scenario change was made.

## Engine mechanism for P3: men without bayonets in a bayonet fight (dm_, 2026-12-02)

**Switch `nobay_k`** (tuning.rs; adopted, default 1). Unit tag `no_bayonet` on the library `militia` (reach 1.2 m,
the clubbed musket) and `rifleman` ('Frontier riflemen (no bayonets)', reach 1.0 m) types.

Sources. Tarleton 1787 p. 216 [V]: 'the militia, after a short contest, were dislodged'. Morgan to Greene,
19 Jan 1781: the militia 'kept up a Fire by Regiments retreating agreable to their Orders'; Mackenzie, *Strictures*
(1787): they 'gave way on all quarters, and were pursued to their continentals'; Brandon: 'driven back a hundred
yards' by 'the violent shock' (all as quoted in JAR 2025, re-read this session [S]). Bunker Hill and Guilford:
most colonial muskets had no bayonets and the defenders left the redoubt when the regulars came over it with the
bayonet; the NC militia fired and went back (conduct/bunker_hill_guilford.md A.5-A.6, B.5 [S]).

Formula (combat.rs `nobay_held`). For foot x carrying firearms and tagged `no_bayonet`, against enemy foot y not
so tagged, with a longer melee reach, facing x with its front, not broken into and not fleeing:
h = files_intact(y.cohesion) (the pike hedge's own measure). Then
- x's shove on y is multiplied by (1 - h): men cannot lean on the points, only press where the files have come
  apart;
- y holds x off by h in `held_off` (as a pike hedge does past `reach_gap_m`): x gives ground step by step
  facing the enemy (`pedem_k`), is not pressed into its own ranks, and the ground given costs it as ground before
  a hedge does (push_ground). No constant is added; the lethality terms are unchanged (`steel_k` already makes a
  firearm melee near bloodless).

`nobay_k` 2 (tested, not adopted) also makes a body under `volleys_then_retire` retire as ordered as soon as it
has been held off by bayonets with volleys unfired. It faces about while still in contact and is caught from
behind: militia-British contact 12-174 body-min (seeds 1-8) against 9-58 with 1, and the militia rout at
07:13-07:16 in seed 1. A retire that steps back facing until clear needs a movement change (movement owner).

Results (rebased on b721fd9):

| | nobay_k 0 | nobay_k 1 |
|---|---|---|
| Militia-British infantry contact, body-min, seeds 1-8 | 168, 17, 161, 96, 79, 147, 184, 141 | 58, 9, 42, 29, 29, 29, 37, 25 |
| Battle fidelity, 16 seeds | 72.2 (us 15, br 1) | 72.5 (us 16) |
| Pod A/B, 15 battles x 4 seeds | | Cowpens 73.1 -> 72.0, all other scenarios identical (sum -1.1, threshold 40) |
| `dp_militia_retired_left` (8 seeds) | 0.28 | 0.47 |
| `dp_howard_charges` | 0.18 | 0.59 |
| `k_line_howard` / `k_bayonet` | 0.62 / 0.63 | 0.19 / 0.10 |
| `br_breaks` median | 07:45 | 07:37 |
| `battlesim inv` seeds 1-4 | 0 | 0 |
| Realism audit seeds 1-4 (mean face3, holes) | 1.96, 0.76 | 1.97, 0.47 |

P3 now matches in kind: the battalions give ground before the bayonets and leave the fight in minutes. The next
divergence is that the British line now breaks before it reaches Howard in more seeds (`k_line_howard` falls).
Its companies rout one at a time under the militia's and riflemen's fire at low loss (a 7th Foot company at 07:04
in seed 4, with or without the switch). That is the cohesion and morale collapse at low loss (co_ owner), which
the long militia melee used to hide: a masked mechanism, not a reason to keep the militia locked.

### retire_face_k with nobay_k 2 (adopted, dm_)

A formed foot body falling back under orders while an enemy's points still hold it (the `pedem` mark that
`pedem_referre` sets when a hedge or bayonets hold it off) steps back facing that enemy at its walk (ut.walk x
formation speed x (1 - fatigue/2), the pedem step), and faces about only when the enemy is beyond its charge
distance (`inf_charge_dist`) or no longer an intact hedge (movement.rs, tactics.rs `pedem_hold`). With it,
`nobay_k` 2 is adopted: a fire-and-retire battalion reached by the bayonets with volleys unfired retires as
ordered, still facing them. Source: Morgan to Greene, the militia 'kept up a Fire by Regiments retreating agreable
to their Orders' (JAR 2025 [S]); Livy 8.8.9 'pedem referentes'.

| | nobay_k 1 | nobay_k 2 + retire_face_k 1 |
|---|---|---|
| Militia-British contact, body-min, seeds 1-8 | 41, 31, 30, 86, 55, 62, 39, 29 | 88, 24, 19, 24, 40, 29, 19, 64 |
| 16 seeds, on 7c2d258 | 73.2 (us 16) | 71.8 (us 15) |
| 16 seeds, on 2ece3be (after line_threat_k) | 71.3 (us 14) | 71.1 (us 15) |
| Pod A/B 24 seeds | | -2.2 (threshold 16): Cowpens 73.2 -> 71.3, all else identical |
| `dp_militia_retired_left` / `k_line_howard` / `k_bayonet` (16 seeds) | 0.69 / 0.31 / 0.34 | 0.74 / 0.42 / 0.44 |
| `k_washington_dragoons` | 0.81 | 0.47 |
| inv seeds 1-4 (Cowpens, withdraw_no_pursuit, gun_vs_line) | 0 | 0 |
| Audit seeds 1-4: face3, holes | 2.04, 0.54 | 1.19, 0.39 |

The battalions now give way and fall back facing the bayonets; the British reach Howard more often. The militia
still lose men to fire while retiring and some rout (seed 1, 07:09-07:10). Washington's charge on the dragoons
fires less often, because the dragoons now meet the militia in a different place.

## Fresh phase pass on 11c84fb (dcw_, 2026-12-02)

Base: origin/main 11c84fb (nobay_k 2, retire_face_k on). 16 seeds: battle fidelity 68.3, us 13 / br 3.

| Phase | Sim (seed 1 traced, seed 2 checked; 16 seeds) | Match? |
|---|---|---|
| Militia fire and retire round the left | The militia fire from 07:00, give way before the bayonets at 07:02-07:03 and go left (`dp_militia_retired_left` 81%) | yes in kind |
| **British line reaches Howard** | **Every British company routs one at a time at 07:06-07:18, at p50 31-34% losses** (`k_line_howard` 12.5%, first contact 07:06; `dp_brline_on_howard` 0%), against Tarleton p. 216 'the British approached the continentals. The fire on both sides was well supported' | **no: first divergence** |
| Howard's misread retreat and volley, Washington, the 71st, collapse | follow from the above (`k_bayonet` 44%, `k_71st_right` 12.5%, `k_washington_dragoons` 81%) | partly |

What breaks the line (seed 1, casualties by shooter to 07:08): about 65 of the ~100 British casualties come from the
four militia battalions, at 12-15% casualties per shot over 0-60 m: the `musket` table `p_at` 0.07-0.12, times
`first_volley` 2.0, times the controlled-volley accuracy 1.3. About a third of the militia's shots are fired at 3-15 m
while they step back facing the bayonets (Morgan: 'a Fire by Regiments retreating'). The rifles add about 18. Howard's
right-hand Virginians add 7 on the 7th Foot after it follows militia bn 1 across Howard's front. 7th Foot morale
drain: loss 47%, flank 18%, shock 23%. `first_volley` 2.0 is unsourced (musket_fire.md 1b, searched, not found):
an open engine item, not changed here.

**Data change (adopted): the rifle screen fires once, then withdraws.** `volleys_then_retire` 2 -> 1 on the rifles.
JAR 2025 (conduct/cowpens.md 4.2 [S]): the skirmishers 'fired once, probably from behind trees, then withdrew'. NPS
[V]: they fired on the line as it formed and advanced, then fell back on Pickens. Rifle coys 2 and 3 now retire at
07:00. Coys 1 and 4 often evade a charge before completing a reload and retire later.

| 48 seeds (1-16 + 17-48) | base | rifles fire once |
|---|---|---|
| battle fidelity | 68.2 (68.3, 68.1) | 70.4 (69.3, 70.9) |
| winners | us 38 / br 10 | us 42 / br 6 |
| `br_breaks` | 0.83 | 0.96 |
| `k_line_howard` / `k_bayonet` | 0.29 / 0.46 | 0.23 / 0.35 |
| `k_washington_dragoons` | 0.77 | 0.65 |
| inv seeds 1-4 | | all 0 |

Scenario-only: no other battle is touched. The company routs at 07:06-07:15 remain; they come from the militia fire
and from the morale model at about 30% loss, not from the rifles.

## Opening-volley double count removed (`first_care_k`, fv_, 2026-12-02)

Root cause of the 12-15% per-shot militia fire (previous section): the weapon's `first_volley` 2.0 ('loaded,
aimed, clear air', unsourced) multiplied the hit chance on top of the controlled-volley accuracy 1.3 (aim under
command) and the clean air the smoke field already gives a first volley; the `p_at` table is average battle
practice, not a later-volley floor. The engine models no fouling (misfire is constant per shot). Sources searched
for a first-to-later ratio (Hughes, Nosworthy, Muir, Haythornthwaite): none found (musket_fire.md 1b).
`first_care_k` 1 (adopted) drops the factor. Engine-wide: pod A/B 24 seeds -5.4 (threshold 16, not WORSE),
inv 0 on 15 battles x seeds 1-4, realism audit seeds 1-2 no worse (face3 300.5 -> 293.8, holes 21.8 -> 21.8).

| Cowpens, pod 24 seeds | first_volley 2.0 | first_care_k 1 |
|---|---|---|
| battle fidelity | 72.0 | 68.2 |
| winners | us 22 / br 2 | us 19 / br 5 |
| militia casualties per shot, 20-60 m / 60-120 m (seed 1) | 11.2% / 11.2% | 7.5% / 6.0% |
| British company routs (seed 1) | 07:07-07:16, five before Howard | 07:08, 07:19, 07:19, 07:26, 07:31 |
| `howard_contact` / `k_line_howard` / `k_71st_right` / `k_bayonet` | 0.81 / 0.42 / 0.44 / 0.44 | 0.95 / 0.47 / 0.56 / 0.50 |
| `br_breaks` / `ratio` / `dp_militia_br_left` | 1.00 / 0.80 / 0.28 | 0.81 / 0.59 / 0.17 |

The phase the pass named (P2: the British line reaches Howard and a firefight follows, Tarleton p. 216) now
happens more often. The next divergence moves to P3/P4: with the lines in contact, Howard's line sometimes breaks
after the misread retreat (seed 1: the American army breaks at 07:43 and the British win). That is the cohesion and
morale collapse at low loss (co_ owner): a masked mechanism. Waterloo 79.2 -> 78.7 (`fr_breaks` 1.00 -> 0.90,
`k_cav_squares` 0.41 -> 0.48, `k_quiot_lhs` 0.55 -> 0.49); Austerlitz 77.6 -> 76.5 (`k_friant` 0.74 -> 0.60,
`k_rapp` 0.15 -> 0.30, `dp_rguard_counter` 0.39 -> 0.49; one Allied win in 24).

## Phase pass after first_care_k: what loses the battle (fv_, 2026-12-03)

Traced seeds 1, 10 and 13 (the American breaks in 16) with 60 s snapshots on 7d12845. Howard's misread retreat is
handled correctly: at 07:20 his five bodies go to Moving at morale 0.88-0.93, cohesion 0.99, Steady; they face
about at 07:22-07:23 and charge at 07:25-07:26, routing 7th Foot 2, Legion 1 and the 17th Dragoons. At the 07:35
army check Howard's line has 18 of 278 (value-weighted) lost or fleeing in seeds 1 and 13. The break comes from:
1. **Militia pinned before Howard (P1-P2).** The battalions give way before the bayonets at 07:02 but the
   western ones must cross Howard's front to `retire_to` (1460, 690) behind his left. Stepping back facing the
   bayonets (pedem_referre) they meet Howard's line (abutting bodies, no intervals) and the step-back is 0
   (BSIM_DEBUG_GIVE: bns 2 and 3, 0.00 m a tick from 07:06 to 07:28): 10-20 min of melee 20-25 m before
   Howard's front, which masks his fire. They rout or surrender there; militia 138-161 of 177 lost or fleeing at
   07:35 (`BSIM_DEBUG_ARMY=cmd`), and with Washington (40-77 of 77) that crosses the army threshold.
2. **Cohesion zeroed by fugitives, never re-dressed.** Routing militia running through Howard's 2-rank line
   (router_pass_k: share 1 for a 2 m-deep body) put Continentals and Virginians at cohesion 0.00-0.12
   (seed 10, 07:05:56: Virginia left 1.00 -> 0.00, Continentals 3 1.00 -> 0.06). Cohesion regenerates only with no
   incoming fire, so a line in a firefight stays at 0 until breached: every Continental rout in 16 seeds came at
   cohesion 0.00 at 9-37% loss (`BSIM_DEBUG_COHROUT`), 94-100% of the loss booked to movement (the router pass).

### pedem_oblique_k (adopted d8e4571; local 15 x 24 gate)

A body falling back under orders whose way straight back is shut by a formed friend steps back by the 45 deg
oblique step (the drill's oblique, line_dressing.md; the same 45 deg as line_room_k's going round), whichever side
gains most ground toward its retirement point, still facing the enemy. Source for the behaviour: the militia
'retired around the American left' (Wikipedia after Babits [S]; conduct/cowpens.md 4.3).

| | pedem_oblique_k 0 | 1 |
|---|---|---|
| Cowpens 16 seeds (fastrel, local) | 67.7, us 13 / br 3 | 66.6, us 12 / br 4 |
| `dp_militia_retired_left` / `k_washington_dragoons` | 0.62 / 0.67 | 0.77 / 0.78 |
| local A/B, 15 battles x 24 seeds (seed0 0-20) | | +1.7 (threshold 16): Cynoscephalae +1.8, Cowpens -0.4, Pydna +0.2, rest within 0.1 |
| inv 15 x seeds 1-4 (with redress_fire_k) | | 0 |
| audit seeds 1-2 (with redress_fire_k) | face3 298.2, holes 22.0, idle_off 9.06 | 295.8, 21.2, 7.73 |

Seed 1: militia bn 3 now gets round Howard's left (07:09 at 1407, 783) but is caught there by the light infantry
following round and surrenders; bn 1 (the westmost) is still pinned before Howard's right: 300 m of front to
cross. The cohesion item below is the larger part.

### redress_fire_k (adopted a7d89e5; local 15 x 24 gate)

Cohesion regenerated only with no incoming fire (morale.rs `quiet`), so a line put out of order (fugitives
passing through, casualties) stayed out of order for a whole firefight. Filling vacancies and dressing the
ranks and files was the sergeants' and file-closers' work in action (Spring, With Zeal and with Bayonets Only,
via warhistory.org 2021 [S]; the dressing commands, Asclepiodotus xii.11 [V], line_dressing.md). With the switch a
halted formed body out of hand contact re-dresses at the existing rate under fire too; a melee still stops it.
No new number.

| | redress_fire_k 0 | 1 |
|---|---|---|
| Cowpens 16 seeds (with pedem_oblique_k) | 66.6, us 12 / br 4 | 68.5, us 12 / br 4 |
| Continental routs at cohesion 0.00 (16 seeds) | 7 of 7, at 9-37% loss | 3 of 8 (four at 0.67-0.84) |
| local A/B, 15 battles x 24 seeds | | +0.6 (threshold 16): Thermopylae +1.8, Pharsalus +1.5, Hydaspes -1.2, Cynoscephalae -1.0, Marathon -0.9, Austerlitz +0.7 |
| inv / audit | see pedem_oblique_k table (both on) | |

Still open at Cowpens: the westmost militia battalion has 300 m of Howard's front to cross (his bodies abut; the
grading note's 'battalion intervals' are not in the deployment), and the router pass zeroes the order of a
2-rank body in one passage (share uses penetration / depth, and a 2-rank line is 2 m deep).


## Deep pass (cd_, 2026-12-05): the charge loop

Base origin/main 0a34f0c/4e9700b. 24 seeds: battle fidelity 71.7, us 22 / br 2; 8 seeds 71.0. Points lost: disposition
12.7, contact 8.1, losses 4.5 (8 seeds). The four late keyframes (`dp_brline_on_howard` 07:35, `dp_71st_on_right`
07:45, `dp_washington_br_right` and `dp_militia_br_left` 07:55) and the late contacts (`k_71st_right`, `k_line_howard`,
`k_bayonet`) fail for one reason: the British army breaks at 07:19-07:54 (24-seed median 07:28; history ~07:50-08:00,
Wikipedia/NPS [S]), so the 71st is already going back (s1 07:42 at y 2398, facing west) and Washington's command has
nothing standing at 07:55.

**First divergence, all 8 seeds:** the British front-line companies rout one by one at 07:06-07:12, the 7th Foot's
left company first (s1-s8: 07:06-07:10). Seed 1, 7th Foot coy 1 (85 men, morale 0.74): it charges militia bn 1 at
07:02 from 88 m, then **crashes into it 25 times in 4 min (07:04-07:07)**: the battalion steps back facing the
bayonets (nobay_k 2, retire_face_k) at its walk, and every time the gap opens the company starts a new charge at the
run (tactics.rs decide_attack: d < charge distance -> Charging) and strikes a fresh impact at its own ground speed
(1.6-1.8 m/s). Each impact costs the militia men (US impact casualties 30-55 a run, ~20% of the American loss) and
the company a recoil (files x 0.005, ~0.28 a crash, ~7 men in all) and a shock; and the chase at the run pulls it
110 m east, facing 60 deg, across the front of Howard's right-hand Virginians, who shoot it in the flank (flank drain
0.1/min from 07:07). It routs at 07:08 with 24 of 85 lost (fire on it to 07:09: militia 6.9, Virginians 5.7, rifle
coy 1 3.9). 38-120 impact events a run against ~11 British foot bodies (base, seeds 1-8).

Two mechanisms, both general, behind switches at 0 (byte-identical: `battlesim eval` 15 battles x seeds 1-4
`--json` cmp against 4e9700b):

- **`recharge_k`** (tactics.rs decide_attack): foot that has struck a body in a charge does not charge that same
  body again at the run within a bout's lull (`bout_lull_s`, 90 s, the engine's own lull): it follows it up at its
  marching pace. A charge is one rush whose effect is moral at the onset (du Picq); a body giving ground is followed,
  not charged anew at every step back. No new number.
- **`impact_rel_k`** (combat.rs impact): the impact is driven by the closing speed (the attacker's velocity less
  the target's along the line between them, capped at the attacker's own), not the attacker's ground speed; the
  foot's recoil is scaled by the same closing share. Elementary mechanics: the momentum exchanged in a collision is
  set by the relative velocity.

| Cowpens | base | recharge_k 1 | recharge_k + impact_rel_k |
|---|---|---|---|
| 48 seeds battle fidelity (bs_v2, on 0a34f0c) | 70.9, us 43 / br 5 | 70.9, us 44 / br 4 | 71.9, us 46 / br 2 |
| impact events a run (seeds 1-4) | 85, 38, 73, 65 | 10, 8, 6, 14 | |
| army break (seeds 1-4) | 07:19, 07:42, 07:54, 07:20 | 07:30, 07:26, 07:35, 07:43 | |

`impact_rel_k` alone, 24 seeds: 71.7 -> 71.0 (noise); impacts per run unchanged (the loop stays, each crash costs
less). With the loop gone the 7th Foot's company still routs at 07:06-07:09: it follows the militia battalion at the
walk 1-3 m off, east across Howard's front (facing 60), and the Virginians' fire breaks it (24 of 84 lost). The
off-axis follow is `axis_keep_k`'s case (c7feaf5, not adopted); with recharge_k it is 71.8 at 48 seeds (noise).

Inputs tried as diagnostics (not adopted, no source change): British line morale 0.95 (24 seeds 65.3, br 8: a
sturdier line wins, so the break is not simply a weak line); the 7th and Legion infantry as one body each (Babits'
unit strengths, 48 seeds 72.1); light infantry at Babits' 42 + 31 (70.1; with single bodies 71.9); the Legion
dragoons sent at the rifle screen at 06:46 (69.9, the rifles evade and stop firing); Howard's misread order keyed to
the 71st's approach as well (71.0-71.6). None moves the score past seed noise (about +-1 at 48 seeds).

### Gates (cd_, local; the pod is down)

- **`recharge_k` 1**, 15 battles x 24 seeds (seed0 0-20, bs at 5536105): sum **+2.6** (threshold 16, not WORSE):
  Cynoscephalae +1.5, Austerlitz +0.9, Cannae +0.7, Hastings +0.5, Thermopylae +0.5, Zama +0.4; **Cowpens 71.7 ->
  70.4 (-1.3)**, Pharsalus -0.8, Pydna -0.2. `battlesim inv` 15 x seeds 1-4: all 0. Realism audit seeds 1-2 (120 s
  snaps, 15 battles): face3 3.27 -> 3.35, holes 1.02 -> 1.20, idle_off 0.42 -> 0.41, edge 0.16 -> 0.24 (Cowpens
  itself better: face3 2.33 -> 1.11 on s2; Waterloo, Pydna s2 and Pharsalus s2 worse, trajectory changes).
  Formation audit FAR fault share 0.141 -> 0.157. Cowpens at 96 seeds: 70.0 -> 70.5. **Not flipped**: the battle's
  own 24-seed score falls and the audit is mixed; it stays at 0.
- `impact_rel_k`: Cowpens 24 seeds 71.7 -> 71.0, not gated.

### Washington's charge on the 17th Light Dragoons (open)

`cav_gives_way` events over 24 base seeds: Washington's horse turns before the 17th in 6 (s2, s4, s5, s8, s13, s15),
and in s8 that loses the battle (the 17th then breaks militia bns 1-2 at 07:23-07:24 and the American army breaks
at 07:41). `cav_decide` gives way the side with the smaller contact pressure, and the pressure counts the men in the
contact width only: s5, 3rd Continental Light Dragoons 81 men, 41 m front, cohesion 0.80, P 44.1, against the 17th
47 men, 24 m front, 0.84, P 47.1. The 34 Continental files beyond the 17th's front count for nothing. In s8 the
mounted militia turned first and its fugitives passing through the Continentals cut their cohesion 0.76 -> 0.12
(router pass) before they met the 17th. Tested and not adopted: Washington's horse at Babits' strength (82 + 30 NC/Va
+ 25 SC state + 45 militia dragoons = 182, conduct/cowpens.md 2.1; 96 seeds 70.0 -> 69.6, size does not enter the
decision); Washington's charge keyed to the 17th being engaged (the source's condition; 96 seeds 69.4: the 17th
seldom reaches the militia, so Washington seldom charges). The missing mechanism is the overlap of a wider horse
line onto a narrower one's flank; Nolan (1853, archive.org text, searched for 'outflank'/'overlap') gives only the
Gaugamela narrative, no rule, so no switch was written.

### Parked

- `/tmp/claude-0/dpm/cowpens_repulse_wd_parked.patch` (`repulse_wd_k`): for `repulse_k`, a foe retiring under
  orders counts as not coming on, as a holding one does (Brandon: the militia 'drove them back a hundred yards',
  JAR [S]). It seldom fires (0-1 repulses a run: the British companies have a flank threat or have lost more than
  a quarter when they break); 48 seeds 71.3 with recharge_k (noise). Not landed.

## Deep pass 2 (cow2_, 2026-12-06): the militia's way back, on the cell lattice

Base main 4d200dd (lattice_k 3 by default). 8 seeds (0-7) 67.6, us 7 / br 1; seeds 8-23 66.9, us 11 / br 5
(24 seeds 67.1).

**History.** Morgan's plan and the event: the militia fired its volleys and retired 'around the American left to the
rear', behind Howard's Continentals, and re-formed behind the second rise (Wikipedia after Babits 1998 [S];
conduct/cowpens.md 4.3); the 17th Light Dragoons, on the British right, pursued it there and Washington's horse
struck them (NPS brochure [V]). It did not pass through Howard's line.

**Drill.** A line is passed only through openings the line being passed makes for it. Reglement 1791 [V] (archive.org
bub_gb_oVAf_0KIv-gC OCR), Ecole de bataillon V, art. 583-594: the first line, 'a environ vingt pas de la seconde
ligne', goes 'par le flanc ... par peloton, par file', each platoon 'vers l'ouverture de la seconde ligne qui leur
correspondra', while the second line 'devant doubler les sections de pied ferme pour donner passage a la premiere
ligne' (art. 593); Evolutions de ligne art. 548-554 the same for the whole line. Dundas 1788, *Principles of Military
Movements*, 'Passage of lines', p. 134 [V] (archive.org OCR): 'the officers of the second line cause four files of
their platoons to fall back, and again to resume their places when the others have passed'. With no opening made the
line is an obstacle, gone round as any other.

**First divergence (seed 1, trace every 10 s).** The four battalions give way before the bayonets at 07:03-07:04
(nobay_k 2) and retire as ordered on (1460, 690), behind Howard's left. Howard's line stands at y 850: Virginians
1033-1124, Continentals 1-3 at 1163/1208/1253 (44 m fronts, so intervals of 1 m), Virginians (left) 1292-1336; the
widest interval is 17 m, between Continentals 3 and the left Virginians, against the militia's 88-110 m front.
- Militia bn 2 marches straight for its point: at 07:09 its centre is at (1276, 844), its box over both
  Continentals 3 and the left Virginians: its cells bent through the 17 m interval (clear_step on the lattice lets
  the step go as far as the cells make way, 'bending round what holds them'). A British company stays 1 m off it
  all the way, the body widens 88 -> 164 m in the interval and routs at 07:14 (189 of 245).
- Militia bn 3 (in front of Howard's left) goes round the left end by itself but is in hand contact the whole way
  and routs at 07:11 at (1405, 755); its fugitives cut bn 4's cohesion 1.00 -> 0.01.
- On the box engine (lattice_k 0) bn 2's box stopped against Continentals 3's and stood: neither is the history.

**`retire_round_k`** (tactics.rs retire_round / line_round; in the engine at 0): a formed body falling back under
orders whose way to its point is crossed by a formed friendly line standing at its posts, with no interval as wide
as its front, takes the way round the end of that line: two waypoints beside the end, one before the line's front and
one past its rear, each its own extent plus the 3 m dressing tolerance (line_dressing.md) clear, on the end that
makes the shorter whole way to its point. The line is the friend across the way (friend_across_way) and every
standing formed friend closer than the body's front to it or to another of the line (a friend itself marching or
falling back is not a line). No new number.

Seed 1 with it: bn 1 goes round Howard's right (the shorter way from x 945) and stands re-formed at (1457, 689) at
07:21; bn 3 goes round the left; bn 2 now works east along Howard's front, but a British company re-charges it at the
run every time the gap opens (7th Foot coy 2 and Legion infantry 1 'Charging' at 07:10-07:11), so it stays in contact
for 25 min and routs at 07:28. That is the charge loop of Deep pass 1 (`recharge_k`, `impact_rel_k`).

### Washington's horse against the 17th: outflanking (cow2_)

Deep pass 1 found the missing rule (a horse fight weighs only the men in the contact width) but no source. Warnery,
*Remarks on Cavalry* (1798; archive.org remarks-on-cavalry-1798, OCR read) [V]: 'The most simple manner of gaining an
enemy's flank, is by extending the front, until it exceeds the length of that occupied by them, which is called
outflanking'; at the pond (Haddick's hussars) 'our squadrons ... outflanked them, at length by half a squadron;
fronted, charged, and dispersed them'; and among the accidents that throw even the best horse back, 'a wing out
flanked'. The engine has the foot form of this (`overhang_wrap`: free wing files curl round the flank over ~3 min of
contact), which a horse fight decided in about a minute (cav_decide, cav_melee_s 60) never reaches.

**`cav_overlap_k`** (combat.rs cav_overlap; in the engine at 0): in cav_decide each side adds the weight of its files
beyond the other's front on either side, up to the other's depth (the length of the flank they wheel onto), at its
own pressure per engaged metre of front; a side is not overlapped where its own front there is held by another enemy
or a friend of the outflanked body stands within 30 m of that flank (overhang_wrap's tests). No new number.

Cowpens 24 seeds (0-23): base 67.1 (us 19 of 24 over the two runs), cav_overlap_k alone 70.0 (us 21; drag_r_routed
0.95 -> 0.97, k_washington_dragoons 0.48-0.75 -> 0.57); with retire_round_k + recharge_k + impact_rel_k 72.7 (us 23,
br_breaks 0.97, k_dragoons_militia 0.24, dp_washington_br_right 0.12). Not gated yet.

### Gate: retire_round_k + recharge_k + impact_rel_k (cow2_, local, frozen 5ea7310 = 4d200dd + retire_round_k)

| | base | all three at 1 |
|---|---|---|
| Cowpens 24 seeds (gate chunks, seed0 0-20) | 67.2 | **71.4** (+4.2) |
| Cowpens 24 seeds (single-battle evals, seeds 0-23) | 67.1, us 18 | 71.4, us 22 |
| 15 battles x 24 seeds, summed delta | | **+2.7** (threshold 16): Waterloo +1.3, Leuctra +1.2, Gaugamela +0.6, Marathon +0.5; Hastings -3.0, Austerlitz -0.6 |
| `battlesim inv` 15 x seeds 1-4 | | 0 everywhere |
| eval 15 x 4 --json at 0 vs main 4d200dd | identical | |
| Realism audit (--cells, seeds 1-4, 300 s snaps, sum over 15) | | holes 20.8 -> 17.9, rout_thru 0.045 -> 0.018, spread 240 -> 237, drift_idle 29.7 -> 29.3, xcell_f 0.060 -> 0.043, xself 15.3 -> 14.7, face 101 -> 101; **idle_off 4.12 -> 5.44** (Pydna 0.36 -> 0.80, Zama 0.26 -> 0.64, Agincourt 0.10 -> 0.29), melee_far 0.020 -> 0.035 |
| Formation audit (seeds 1-4), fault share | | **FAR 0.106 -> 0.121**, CLUTTERED 0.050 -> 0.053, MISFACED 0.025 -> 0.026 (Cowpens FAR 0.045 -> 0.077, CLUTTERED 0.054 -> 0.017; Marathon FAR 0.193 -> 0.009, Thermopylae 0.062 -> 0.123: four seeds swing whole trajectories) |

Phase effect at Cowpens (24 seeds, base -> all three): British army break median 07:25 -> 07:36-07:40 (br_breaks
0.85 -> 0.86-1.00; history ~07:50-08:00), howard_contact 0.86 -> 0.95, k_line_howard 0.38 -> 0.46, k_bayonet 0.36 ->
0.56, k_dragoons_militia 0.09 -> 0.46 (the 17th now reaches the retiring militia), k_washington_dragoons 0.48 -> 0.63.
With cav_overlap_k as well, 72.7 (us 23).

**Not flipped.** The score gate passes and inv is 0, but the user's flip rule needs the realism and formation audits
no worse, and idle_off and the formation FAR share rise (whether that is the four-seed trajectory noise visible at
Marathon or a real cost is not settled at 4 seeds). Flip patch kept: /tmp/claude-0/dpm/cow2_flip_rci_parked.patch
(three value lines in tuning.rs).

### Still open

- **British break timing.** The companies still rout one by one at 07:06-07:20 with all four switches (seeds 1-4: the
  7th Foot's left company at 07:06-07:08 in three of four). Seed 1 (retire_round_k): it starts at morale 0.74, loses
  14 of 85 (16%) at 07:03-07:07 to the militia's fire and a bout, loss drain 0.03-0.06/min, Wavering at 07:08 (0.38).
  That is the loss drain at low loss (the cohesion-collapse owner), not the militia's route.
- **The militia's flank.** By the shorter-way rule, the battalion before Howard's right (bn 1, x 945) goes round
  Howard's right end and behind the line to its point; Morgan's plan sent all of it round the left. Both are the same
  rule; the sources do not say which way bn 1 went, and the retirement point is behind the left.
- **cav_overlap_k** is not gated (only one gate at a time on the shared machine).

## Deep pass 3 (cow3_, 2026-12-09): the British companies' morale at low loss

Base main d10f1a1. Question (Deep pass 2, 'Still open'): with retire_round_k, recharge_k and impact_rel_k on, the
British companies still rout one by one at 07:06-07:20 (history: the army breaks about 07:50-08:00). Why do
morale and cohesion collapse at 16-26% loss?

### What the sources say the breaking point is

- morale_cohesion.md 2 (table, low-medium confidence): Napoleonic battalion breaks at 25-40% cumulative loss;
  ancient line 15-25% (low). 9.1: the loss law is to be tuned against Clark's ~40%.
- params/morale.md 1 [S]: Hoghton's brigade at Albuera held at about two-thirds lost (Oman IV pp. 386-387); the
  1/27th at Waterloo held in square at 64-68%; recommendation: a broad curve centred near 40%.
- Bunker Hill 1775 [S, Britannica/Wikipedia]: the British came back to the attack twice, 1,054 of about 2,200-2,400
  hit (~45%). Guilford Courthouse [S]: ~25% British losses, the field held.
- Cowpens: Babits's own article 'Cowpens, South Carolina', *Encyclopedia of the American Revolution* (Gale,
  encyclopedia.com) [V, read through a fetch summary with short quotes; the book itself, *A Devil of a Whipping*
  1998, was not readable: archive.org lending copy, search-inside 403]: the 7th Foot (177) were 'enlisted
  recruits'; the militia got off five volleys; over half of all British casualties came in that phase and 'about
  40 percent of the officers went down'; the British re-formed and fought Howard's line at under 40 yd, a firefight
  that 'lasted less than ten minutes', and broke only after the Continentals' close volley and bayonet charge, with
  Washington's horse and Pickens's militia on the flanks. Inference (mine): about 340 killed and wounded of ~810
  infantry, half in the militia phase, so the line went on toward Howard with roughly a fifth of its men and 40% of its
  officers down, and broke at about 35-40% hit, by shock and envelopment rather than attrition.

So a company of 18th-century line infantry pressing a retiring enemy should not break at 16%.

### Trace (seed 1, candidate set g1ft, BSIM_DEBUG_MOR / BSIM_DEBUG_LULL / BSIM_DEBUG_CAS; t from 06:45)

7th Foot coy 1 (quality 0.55, experience 0.15, morale0 0.74, sens 0.93):
- 06:59-07:02: under rifle and militia fire, loss 1 man; morale 0.739 (recovery 0.017-0.029/min cancels the drain).
- 07:03:00-07:03:30 (t 1082-1110): charges militia bn 1, loses 8.5 men (10%) in 30 s; shock -0.01; the
  charge falters short of the militia (falter -0.05, combat.rs). Morale 0.739 -> 0.654.
- 07:03:30-07:07:30 (t 1110-1360): in bouts with militia bn 1, which gives way (nobay_k) on its oblique back toward
  Howard's left; the company follows it. It loses 1 man in 4 min, but its morale falls 0.654 -> 0.507 (-0.035/min):
  the loss term m_loss_k x lr / m_loss_ref on the 5-min smoothed loss rate of the 07:03 burst, and **no recovery at
  all** (recovery 0.017/min computed and withheld): under contact_rec_k 3 a body 'at close' (contact, a lull, or an
  enemy within 16 m) never recovers the blow terms. The company was never pushed back (beaten_t never set): it is the
  winner of every bout.
- 07:06:30-07:08 (t 1360-1440): its oblique has carried it to 70-80 m before the right-hand Virginians (Howard's
  right), who fire into it (13 men from fire, 4 in the bout in 80 s); the threat on its flank doubles the loss harm
  (flank_harm), and it routs at 07:08 at 25% loss.

The loss term is linear in the rate, so its time integral is m_loss_k / m_loss_ref x sens = 2.8 morale per unit of
cumulative loss: with no recovery a 0.74 company at sens 0.93 routs (th 0.245) at (0.74 - 0.245) / 2.8 = 18% lost.
That is the engine's breaking point at close; it sits in the ancient band (15-25%), below the musket-era 25-40%.

Rout survey at defaults (BSIM_DEBUG_ROUTLOSS, new, debug only; formed foot routing before the army break, seeds 1-8):

| | n | loss at rout p10 / p50 / p90 | in melee | drain recovered |
|---|---|---|---|---|
| Cowpens, British | 45 | 0.21 / 0.28 / 0.40 | 42 | 36% |
| Cowpens, American | 19 | 0.15 / 0.20 / 0.34 | 19 | 66% |
| Waterloo, French | 233 | 0.13 / 0.35 / 0.65 | 118 | 79% |
| Waterloo, Allied | 229 | 0.20 / 0.40 / 0.75 | 176 | 88% |

(Austerlitz rows were lost to interleaved output in the parallel run.) Waterloo bodies break across the sourced
range; the Cowpens British, nearly all in hand contact with an enemy that gives way, recover a third of what they
lose and break low.

### `win_rec_k` (morale.rs, in the engine at 0)

contact_rec_k level 2 withheld recovery only from a body getting the worse of it ('men who are winning the shove keep
their heart'); level 3, the default, made the blow terms (losses, push) unrecoverable for every body at close,
winners included. Its own grounds (Sabin p. 15; du Picq) are men 'cut down and driven back face to face'. At 1:
under contact_rec_k 3, the blow terms stay unrecoverable only for a body driven back in the last 3 x bout_lull_s
(`beaten_t`, the push loser). A body at close that is not being driven back (it presses a retiring enemy, or holds)
gets its ordinary recovery. No new number.

Seed 1 with it (on g1ft): 7th Foot coy 1's drain at 07:03-07:07 falls from -0.035 to -0.024/min (0.654 -> 0.556
instead of 0.507). It still routs at 07:08: its oblique after militia bn 1 brings it 70-80 m before Howard's right
Virginians, and their fire into its flank (13 of the 17 men it loses after 07:06) with flank_harm's doubling breaks it.
That is the Deep pass 1 case (the company follows the militia east across Howard's front, axis_keep_k), not
morale.

Cowpens 24 seeds (eval --runs 24 --seed0 0):

| | old defaults (d10f1a1) | + win_rec_k | g1ft (= main's defaults since 70fa4d7) | g1ft + win_rec_k |
|---|---|---|---|---|
| battle fidelity | 67.2 | **69.6** | 69.9 | **67.2** |
| us_win | 75.0% | 83.3% | 83.3% | 70.8% |
| br_breaks (median, s from 06:45) | 2250 | 2550 | 2760 | 3150 |
| howard_contact | 4.2% (median 1330) | 4.2% | | 75.0% (median 2158) |
| br_losses | 0.484 | 0.592 | 0.498 | 0.502 |

Rout survey on g1ft, seeds 0-23 (formed foot before the army break): British loss at rout p10 / p50 / p90 0.19 /
0.31 / 0.42 -> 0.25 / 0.32 / 0.43 (inside the sourced 25-40%); British break times (21 vs 18 British wins) median
07:36 -> 07:38; **American army breaks 5 -> 8 of 24** (07:27-08:05), American bodies routing at 0.20-0.21 loss, all
in hand contact, flank 10 -> 17% of their drain.

What it shows: the morale fault is real and general (a winner at close recovered nothing), and fixing it moves the
British line to Howard as history has it (howard_contact 0.75, the break later). But on the new defaults the American
side then loses more often: Howard's line and the militia now face a British line that is still standing when it
arrives, and they break at 20% loss in contact (the masked mechanism found under first_care_k, Deep pass 'fv_').
Cowpens goes down, so the gate cannot pass (target battle must go up); the full gate was not run. Kept at 0.

### Next

- The company's oblique pursuit across Howard's front (axis_keep_k's case): the first divergence on seed 1 with
  win_rec_k on. A body following a retiring enemy that falls back behind a formed line should halt and re-form out of
  that line's fire (the British re-formed before advancing on Howard, Babits's entry), not follow it into the line.
- The American side's breaking point in contact (20% loss): Howard's misread retreat and the Continentals'
  endurance. Re-test win_rec_k after both.
- Waterloo / Austerlitz with win_rec_k (main a17d062 defaults, seeds 0-7): Waterloo 82.1 -> 79.9, Austerlitz 74.7 ->
  75.7; both inside 8-seed noise (3-9 points a battle at 4 seeds). Not run at 24 seeds.
- The fmath_guard test fails on main for six `.hypot` lines in obj_done_k / sup_mutual_k / sup_cycle_k code (the
  coordinator's `.dhypot` handoff in WORKSTREAMS.md); win_rec_k adds no transcendental call.
