# Hastings: battle circumstances as sourced inputs

Scenario: `scenarios/hastings.json`. Data change only (no engine code). Tag ch_.

## Diagnosis (before)

8 seeds at HEAD 91f0c90: battle fidelity 66.5, Norman wins 7/8, the English army breaks at a median 14:01
(sourced 16:00-18:30), Gyrth and Leofwine rarely killed in the window, Harold "never" at the median.

The first divergence is the same in every seed (1-8): the easternmost fyrd body, Fyrd (eastern shires) 6, routs
between 10:16 and 10:42, an hour into the fighting, and Leofwine dies with it. Snapshots (seed 1, 10:15-10:23) show
Franco-Flemish infantry 2 and 4 and Boulogne knights 6 and 7 at y 462-517 around x 1310-1340: round the east end of
the English line (x 1331) and behind it (the English face south, +y). The block is pushed with mag 1.0 from three
bodies at once while held on two faces (`cramped`, combat.rs give-ground disorder), its cohesion falls 0.95 -> 0.11
in two minutes, the line is breached, and the east wing unrolls from there.

The map let them do it. The ridge (`heights[0]`) ran x 450-1600, so the crest went on level for 220 m west and 270 m
east of the English line's ends (673 and 1331). The flank woods and marshes lay 250-370 m further out. That
contradicts the sources on the ground the English held.

## Circumstances checked

| circumstance | source | in the scenario before | action |
|---|---|---|---|
| Flanks on sharply falling ground; line stretched to the tips of the ridge | Historic England Battlefield Report, Hastings 1066 (1995): "the flanks guarded by sharply falling ground", which forced a frontal assault uphill [S, via search extract; the PDF itself returned 403]; Freeman: the line ran to the tips of the ridge, a ravine on the west flank and a boggy stream confluence on the east [S]; William of Poitiers: the line was "very difficult to encircle" [V, already cited in the scenario]; conduct 3.1: flanks covered by wood and wet ground (Bennett p.40) [S] | **No**: 220-270 m of level crest beyond each end | **Encoded** (below) |
| Dense formation | WP: "so densely massed that the dead could scarcely fall" [V in translation: Encyclopaedia Romana; dot-domesday]; Carmen: *cuncti pedites constitere densius conglobati* [V, grading doc]; Henry of Huntingdon: "very closely in a single line" [S, dot-domesday] | Yes: shield_wall, 8 ranks at 0.75 m (front ~877 men over 658 m; English Heritage ~1,000 [M]) | none needed; a narrower file than the library's 0.75 m cannot be set per group |
| A confined position; many left their ranks | Florence (John) of Worcester: "the English being crowded in a confined position ... many of them left their ranks" [V in translation, saxonhistory.co.uk] | Yes, as the pursuit of the Breton flight (scripted orders and discretionary pursuit) | none |
| Forced march; arrived before a third/half of the army was in order | Florence: "led his army towards London by forced marches", "before a third of his army was in fighting order he gave them battle", "one half of his troops was not yet assembled" [V in translation]; ASC D "ere his folk were in battle order", ASC E "before his army had all come" [S] | Yes: army `rest` 0.45 (housecarls 0.55, levy 0.4), starting slow fatigue (1-rest)x0.35 = 0.19; numbers 7,700 are the modern estimate of those present (conduct 2.1) | none: the men who had not come are not in the order of battle, so no further cut |
| A sleepless night | William of Malmesbury: the English "passed the night without sleep, in drinking and singing" [S, dot-domesday] | Partly, in `rest` 0.45 | not changed: no engine state for sleep debt (see "still missing") |
| Fyrd arms and quality | WP: "murderous axes and stones tied to sticks" [S]; library `fyrd` = select fyrd, quality 0.5, discipline 0.3, light armour | Yes | none |
| Norman fatigue from three assaults | (physiology engine: work, W', endurance) | Yes, by the engine | none |
| Feigned flights | WP: used twice (*bis eo dolo*) [V, conduct 12]; Carmen [S] | Yes: scripted 12:30, 14:30, 14:45 | none |
| Late archery, shot high | Henry of Huntingdon, Wace [S]; WP "sagittant, feriunt, perfodiunt" [V] | Yes: 15:30 order and the archers' supply (resupply on) | none |

## Encoding (scenario data)

- `heights[0]` (the ridge): `pts` 450-1600 -> **673-1331**, the English line's ends. The ridge's own profile
  (width 290, h 32) is unchanged. Note on the element.
- `heights[1]` and `heights[2]`: the falling ground at each end, as a gaussian depression (`hill` with negative h):
  - depth **32 m** = the ridge's relief (heights[0].h; conduct 3.1 gives 30-40 m [L]), so the ground falls to the
    valley floor;
  - centre **32 m** beyond each end (x 641 and 1363) = r/sqrt(2), so the steepest fall (the gaussian's inflection)
    is at the end of the line, as "the line stretched to the tips" puts it [D];
  - r **45 m** across ("sharply": the full relief within about 60 m) and **220 m** along, from the forest edge
    (y 300) to the valley (y 720) [X: no survey gives the plan].
- `features`: a **marsh** strip 50 m wide along the bottom of the eastern fall (x 1338-1388, y 300-700): Freeman's
  boggy stream confluence [S]; plan [X].
- The 30 disposition `desc` strings and grading/hastings.md now give the crest as x 673-1331 (text only).

## Results

Local, `battlesim eval`, same binary (HEAD 91f0c90), 32 seeds in two 16-seed batches:

| | seeds 1-16 | seeds 17-32 | mean |
|---|---|---|---|
| battle fidelity before | 65.8 | 64.1 | 64.95 |
| battle fidelity after | 64.5 | 64.0 | 64.25 |
| Norman wins before | 10/16 | 9/16 | 19/32 |
| Norman wins after | 6/16 | 5/16 | 11/32 |

Battle fidelity -0.7 over 32 seeds: noise, not WORSE. Aspects (seeds 1-16, before -> after): disposition
60.5 -> 70.2, leaders 31.8 -> 39.2, contact 64.7 -> 65.7, physical 91.9 -> 93.0 (phys_facing 0.23 -> 0.33),
objective 60.2 -> 49.7, losses 69.2 -> 60.4, event 95.0 -> 77.3. Key checkpoints: disp_leofwine_1200 0.26 -> 0.58,
disp_franco_1200 0.27 -> 0.47, disp_en_1530 0.25 -> 0.41, gyrth_killed 0.23 -> 0.32, leofwine_killed 0.17 -> 0.30,
k_long_assault 0.11 -> 0.18, k_standard 0.10 -> 0.17; nm_win 0.81 -> 0.69, en_losses 0.60 -> 0.38,
breton_rout 0.92 -> 0.62.

`battlesim inv` on Hastings, seeds 1-4: 0 on every count (friend overlap, crossings, enemy-in, fugitives,
teleport/displacement caps).

The east end still gives way early in some seeds (bodies lap the last 10-20 m of the line before the fall), but
less often and later (first E6 rout seeds 1-8: 10:33, 11:26, 13:07, 10:36 ... against 10:16-10:42 in all eight
before).

## What the change exposes (a masked mechanism)

The Norman victories now depended on the unhistorical envelopment. With the flanks closed, most seeds are a
stand-off: the wall holds all day, as WP says, but nothing breaks it by dusk. Seed 2 (after): from 11:45 to 18:15
almost no English body is in melee, English fatigue falls to 0.00-0.07, and the Norman knights (2,500 men) lose
about 150 men all day. The day ends with neither army broken and the English are scored the victors. The missing
pieces are in the engine, not the scenario:

1. **Cavalry fighting at the halt against the wall.** WP has the horse come up and fight with swords "for some
   time"; in the sim the knights' horses refuse the shield wall (`charge_refused`) and the knights hardly fight
   (deep dive root cause 4, hastings_deepdive_report.md).
2. **Sustained assault.** `k_long_assault`: engaged 89/241 min of 11:30-15:30 before, still low after.
3. **Sleep debt and a day standing in the wall.** The slow fatigue store recovers at a halt at 5%/h
   (physio.rs, PROVISIONAL "food, water, sitting down"), which a man standing in a packed wall under attack gets no
   share of; there is no state for a sleepless night (WM). This is a candidate for a general, sourced mechanism.
4. **Leader risk** summed over every body near the leader (deep dive root cause 2): Duke William still dies in
   some seeds.

## Phase pass, the noon collapse (main 356dfb9 / 7d12845, deep_brief.md standard)

Baseline on main: 63.1% (local eval, --seeds 8; winners en 3, nm 13). Medians (s after
08:45): first contact 3992 (09:51), English army breaks 9810 (11:28; target 16:00-18:30), Harold killed 8650
(11:09; target 15:30-17:45). Traces: seeds 1-3, `--trace "*"` plus temporary rout and unanswered-drain prints in
morale.rs (not committed). Columns are the mdrain_acc causes: L loss, S suppression, F flank, U unanswered (fire,
or `helpless_k` on the packed share), C contagion, A army/leader news, T fatigue, X push+shock+breach.

### Phase table

| Phase | History (sources) | Sim (seeds 1-3) | Verdict |
|---|---|---|---|
| P1 08:45-09:50 approach, arrows | Archers first, then foot, then horse (WP); the wall stands on the crest | Arrows first, foot then horse (k_arrows_first 0.89, k_foot_wall 0.95, k_horse_wall 0.97); contact 09:51 | matches |
| P2 09:50-10:30 first assault on the wall | The wall held "without advancing" (WP *sine procursu*), "as though fixed to the earth"; Bretons give way ~10:00-11:00 | East-wing fyrd body steps ~25 m down the slope in Hold, wheels, is taken in the rear by the Flemish knights, packs and routs at 10:11-10:17 | **first divergence** |
| P3 10:30-12:00 Breton flight, pursuit | Bretons flee, the English right pursues and is cut down (WP, Carmen) | Bretons rout (breton_rout 0.98), pursuit losses ok; but the English line is rolling up westward from the east end | partly |
| P4 12:00-16:00 repeated assaults, feigned flights | Fight all day; two feigned flights; wall thinned but intact (WP, Florence "from the third hour until dusk") | English army already broken (10:58-11:41 in the traces) | missing (k_long_assault 0.06) |
| P5 16:00-dusk Harold falls, collapse | Harold killed near dusk, the English break after (ASC D, WP, Jumieges, Tapestry, Lawson) | Harold killed or army broken by ~11:00-11:30; game over by ~14:50 in 15/16 seeds | consequence of P2 |

### Which body breaks first, when, and why

| Seed | First English rout | Time | Loss at rout | Next routs | Army breaks |
|---|---|---|---|---|---|
| 1 | Fyrd (eastern shires) 5 | 10:12 | 16.6% after 16 min melee | E6 10:28, E4 10:41, E3 10:44 | after Leofwine dies 10:29 |
| 2 | E3 | 10:17 | 19.8%, front only | E6 10:21, E2 10:22, W6 10:37 | 10:58 |
| 3 | E5 | 10:11 | 16.4% | E6 10:19, E4 10:31, E3 10:37, E2 10:52 | 11:41 |

Drain shares over the eight English routs before the army break (seeds 1-2): L 28%, U 26%, X 16%, F 9%, S 8%,
C 6%, A 4%, T 4%. Losses at rout 10.7-24.8%. Two of the eight broke by cohesion collapse (coh 0.00 with morale
above th_rout), the low-loss cohesion item another agent owns.

The answers to the coordinator's list:

- **Arrows: no.** For E5 (seeds 1 and 3) the fire term is 0 and `can_reply` is true throughout. The whole U share
  is `helpless_k`: `packed` goes 0 -> 0.95-1.0 at about 10:04 and the press books m_unanswered x packed as
  "unanswered". The U column reads like archery but here it is the press.
- **Feigned flights: no.** None has happened by 10:12 (the Breton rout is the first Norman flight).
- **Leader-loss shock: not for the first routs** (A = 0 on E5/E3); it adds to the army break in seed 1 after
  Leofwine dies at 10:29.
- **Fatigue: small** (T 4%).
- **Loss coefficient a1 (L, 28%) and the press (U, 26%)** carry the drain. X (push+shock) is next.

The mechanism in seeds 1 and 3 (E5): at 09:53-09:54, in Hold, the body steps about 25 m forward (y 500 -> 515-525)
and wheels from facing south (180) to east (88-92 seed 1; -95 then 41 seed 3) against the Franco-Flemish foot at
the E5/E6 junction. Flemish knights 5 come up from the south ((1340,1010) -> (1265,534), 09:57-10:04) and strike
E5 in the rear (aspect 2). E5 is now held on two faces, `packed` goes to 1.0, the helpless drain runs, and it routs
at about 10:12. E6, struck only in front, never packs. The line then rolls up westward. Seed 2's E3 breaks
differently: no wheel, front only (facing about -165), on L + F + X at 19.8% loss.

### Cause and ownership

1. **The wheel out of the line (P2) is the first divergence.** A shield-wall body in Hold leaves the crest and
   turns its front; WP's wall did neither. This is the facing / change-of-front mechanism (tactics.rs facing) and
   possibly the melee closing step (movement), both owned by other agents; nothing landed here. Evidence handed
   on: seed 1 E5 facing 180 -> 88-92 at 09:53-09:54, pos (1264,500) -> (1272,520).
2. **Engine-wide, the loss coefficient a1 (`m_loss_k`)** is already documented as unsourced (tuning.rs,
   morale_cohesion.md). Bodies break at 10.7-24.8% loss after 15-30 min of melee, where the sources' wall lasted
   about seven hours. A sourced rate law would have to come from engagement-duration data (e.g. Helmbold's
   attrition/breakpoint tables, the CDB90 set), fitting the loss rate at which a defender breaks, not this
   battle's score. Proposal only; not done here (no sourced value in hand).
3. **`helpless_k` on a shield wall held on two faces.** Du Picq's text is about men struck without being able to
   strike back. A packed body whose front rank still fights back (`can_reply` true, melee nonzero) books the full
   m_unanswered x packed. A derivation would scale the drain by the share of the packed men exposed to blows
   (front and rear ranks), not the whole packed share. This touches the press (pursuit and casualties area);
   proposal only.

No fix is landed: every sourced lever found lies in another agent's area, and a1 has no sourced value. Hastings
stays at about 63.

## Sources read for this report

- Florence (John) of Worcester, 1066, translation at saxonhistory.co.uk/Battle_of_Hastings_1066AD_Florence_of_Worcester.php
- Primary extracts (ASC D/E, WP, Carmen, Henry of Huntingdon, William of Malmesbury) at dot-domesday.me.uk/hastings.htm
- WP density passage: penelope.uchicago.edu/~grout/encyclopaedia_romana/Britannia/anglo-saxon/hastings/shieldwall.html
- Historic England, Battlefield Report: Hastings 1066 (1995), via search extract; English Heritage battlefield
  description page (no flank detail)

## Deep pass 2 (tag hs_, main 8cc26ca, 2026-12-05)

Baseline, local `battlesim eval --runs 24` (seeds 1-24): battle fidelity **62.8**, Normans 17/24, the English army
breaks at a median **11:04** (target 16:00-18:30). Seeds 1-8: 63.2, median 11:17.

### History as phases

| Phase | Time | What happens | Source |
|---|---|---|---|
| P1 | 09:00-09:45 | Three divisions (Bretons left, Normans centre, French/Flemish right), each archers and crossbowmen, then mailed foot, then horse; the archers come close and shoot up the slope | WP II.17 [V, Latin, Davis & Chibnall]; Jumieges "third hour" [V, extract]; Carmen ll.411-412 [S] |
| P2 | 09:45-10:30 | The foot reach the wall; the English answer with javelins, axes and stones from where they stand ("sine procursu", "maxime conferti"); the horse fight with swords "for some time" (aliquandiu) | WP II.17 [V] |
| P3 | ~10:30-11:30 | The Bretons and the left wing turn, nearly the whole line gives way, William is believed dead and rallies them bareheaded; "aliquot millia" of English pursuers cut down | WP II.17-18 [V]; Carmen [S]; Tapestry [S] |
| P4 | ~11:30-15:00 | Renewed assaults; two feigned flights ("bis eo dolo") each followed by the killing of pursuers; the line stays "very difficult to encircle" | WP II.19-21 [V] |
| P5 | ~15:00-17:00 | The English flag ("Languent Angli"); the archers shoot (high: Henry of Huntingdon VI.30, c. 1130, late); Gyrth and Leofwine fall before Harold (Tapestry); Harold falls "iam inclinato die", at twilight | WP II.23 [V]; Florence [V, translation]; ASC D [S]; Tapestry [S]; Wace (c. 1160-74, late, not used for any number) |
| P6 | dusk | The rest, "prope viribus exhausti", break; the housecarls fight on by the standard; the Malfosse | WP II.23-24 [V]; Carmen "It was evening" [V, extract] |

Lawson, Bradbury, Morillo and Gravett were not re-read in this pass; the phase order is the primary sources'.

### Sim against history (base, seeds 1-8, `run --events`; snapshots every 60 s at seeds 1 and 8)

| Phase | History | Sim | Verdict |
|---|---|---|---|
| P1 | archers, then foot, then horse | k_arrows_first 0.89, k_foot_wall 0.95, k_horse_wall 0.97; first contact 09:51 | match |
| P2 | the wall stands where it is | an east-wing fyrd body in Hold steps ~24 m forward at 09:53 and turns its front (s8: Fyrd E5 (1264,500) -> (1270,524), facing 180 -> 90; its goal (1279,506) set by the thrown-weapon closing, tactics.rs barred_act, nearest enemy Franco-Flemish infantry 3 at 16 m); 475 -> 327 men by 10:14; routs | **first divergence** (as found in the phase pass above) |
| P3 | Bretons give way 10:00-11:00 | breton_rout passes; but the first English routs come 10:08-10:47 in all 8 seeds, mostly E5/E6 (`broke_before_contact` before Flemish knights, "cut off and spent" surrenders) | partly |
| P4 | the wall holds all afternoon | English army broken 10:44-11:55 in 5/8; Normans broken by William's death in 3/8 (10:32, 10:41, 11:33); k_long_assault engaged 67/241 min of 11:30-15:30 | missing |
| P5-P6 | the brothers, then Harold; collapse at dusk | Gyrth and Leofwine die in the morning or not at all; Harold not at the median | consequence |

Worst checkpoints (8 seeds, points lost): en_breaks 6.2, k_long_assault 3.8, harold_killed 3.1, gyrth_killed 3.0,
k_standard 2.5, leofwine_killed 2.1, then the 12:00 and 15:30 dispositions (~0.9 each). All follow the collapse
before noon.

### The fatigue rate

**Formula and sources** (physio.rs, `melee_burst_k` 1): a man exchanging blows spends (10 - 1.5) / (2/3) =
12.75 W/kg above standing (Compendium of Physical Activities 2024; combat_exertion.md 5) for FIGHT_WORK_SHARE 2/3
of his body's contact time (judo effort:pause 2:1; HEMA in armour 90 s : 45 s, Mohammadalizadeh et al. 2024).
Above critical power (0.75 VO2max, Poole 2016) this drains W' (~80 kJ metabolic, Black 2016), refilled in the pauses
(Skiba 2012). Only the front band fights and it is not relieved by the rear (band_relief_s 0). An unarmoured man
fighting without relief is spent in ~6-8 min. So a fyrd front goes 0.17 -> 0.7-0.85 in ~20 min of contact and
stays there (seed 1, W1: 0.52 at 10:00, 0.71 at 10:13, 0.75-0.88 to the rout).

**It is not what breaks the wall.**
1. Counterfactual `melee_burst_k` 0 (front fatigue stays ~0.2-0.3), 8 seeds: 62.9 (base 63.2); the English break
   **earlier** (median 10:52 against 11:17). Tired fronts weaken both sides, and the exhaustion lull (both fronts
   above lull_fatigue 0.75, push magnitude < 0.3) is the only pause an even fight gets.
2. Morale terms (BSIM_DEBUG_MOR, W1 seed 1, 09:52-11:07): under contact_rec_k 3 (blow_only) the fatigue term
   (0.02 x 0.25 in contact x fatigue = 0.003-0.004/min) is in the share the recovery (0.034/min) cancels. What is
   never recovered at close is the loss term, 0.003-0.011/min: about **0.03 of morale per 1% of the body lost**
   (m_loss_k / m_loss_ref x sens 0.91). W1: 0.90 -> 0.57 at 11% loss over 60 min of contact; routed 11:07.
3. Drain table (seed 1, before the army break): fatigue 7%, loss 34%, unanswered (the press) 23%.

**How long can a wall fight by the engine's numbers?** It breaks at ~20% loss in contact (0.03 per 1% from 0.9) and
loses ~0.17-0.2% of its men a minute against one attacker (W1 s1: 462 -> 410 in 59 min against Breton infantry 2,
200 -> 167). So 60-90 min of contact, against the sources' seven to eight hours.

**Sabin's bouts and lulls on a defensive wall.** Sabin (JRS 90, 2000, pp. 6-7, 14-15): formed lines stood a few
yards apart and met in brief, localized flurries; an hour of continuous contact "would surely produce grossly
ahistorical mutual casualties". The engine has the bout end (the loser of the push steps back bout_step_m, both
pause bout_lull_s 90 s, at a rate bout_end_k x push magnitude, so an even fight seldom ends a bout), the exhaustion
lull, and `safety_k` (default 0: blows reach men at the safety distance in safety_duty 0.35 of the time). All three
apply to a wall as to any foot (none is about attack or defence; the wall has room behind, the levy is 95 m back).
But in a lull or at the safety distance a body is still "at close" (lull_left > 0, or an enemy within
2 x bout_step_m), so the loss drain is never offset. W1 was in contact, in a lull or at the safety distance from
09:52 to 11:05 with gaps of 1-3 min: Breton infantry 2 (09:55-10:49), then Breton infantry 3 (from 10:55).

**The ground gives the wall nothing where it fights.** The ridge is a Gaussian of width 290 m, flat at the crest,
so at the line of contact (y 500-515) the slope factor is 1.015 for the English and 0.985 for the Normans (seed 8,
E2 against Norman infantry 8, 09:53). The parked lidar ground (terrain_hastings.patch) is worse with the line where
it is: the summit (abbey terrace) lies south of y 500 at x 1050-1300 (y 500: 82 m, y 550: 85 m at x 1150), so the
Normans fight downhill; it cannot land without re-placing the line on the brow from a source.

When safety_k is on, physio and combat disagree on the time structure (blows in 35% of contact time, exchange work
in 2/3 of all of it). A consistency item for whoever flips safety_k; no effect on the default engine.

### Levers tried

8 seeds (noise about +-2):

| Variant | Fidelity | Winners en/nm | en_breaks median |
|---|---|---|---|
| base | 63.2 | 3/5 | 11:17 |
| melee_burst_k 0 | 62.9 | 3/5 | 10:52 |
| band_relief_s 240 | 62.8 | 2/6 | 11:28 |
| safety_k 1 | 62.8 | 5/3 | never |
| hold_station_k 1 | 64.1 | 2/6 | 11:46 |
| hold_station_k + safety_k | 61.8 | 7/1 | never |
| hold_station_k + safety_k + helpless_geo_k | 63.2 | 4/4 | 11:14 |
| throw_close_k 0 + safety_k | 63.7 | 2/6 | 12:19 |

24 seeds (1-24):

| Variant | Fidelity | Winners en/nm | en_breaks median | disposition |
|---|---|---|---|---|
| base | 62.8 | 7/17 | 11:04 | 44.3 |
| hold_station_k 1 | 63.3 | 8/16 | 11:18 | |
| hold_station_k + helpless_geo_k | 63.9 | 7/17 | 11:46 | 47.8 |

With safety_k the wall holds (dispositions 45.9 -> 52.2% at 8 seeds) but the Normans lose: William is killed in 3
of seeds 2-5 (10:23-11:40) and his army breaks within minutes. His hazard (chief_shield_k) is a per-battle law
(winners 4/58 C-in-Cs killed against ~5% of the men dead); in a fight that lasts all day it accumulates past it
(seed 3: ~0.11 by 10:23, mostly in melee beside Norman infantry 8). That is the next fault once the wall holds.

### Landed in this pass

`hold_station_k` and `helpless_geo_k` (the earlier phase pass's two switches, tuning.rs) in the engine at 0,
byte-identical (15 battles x seeds 1-4, `eval --json` cmp). Their flip waits for the full gate and the 3-day guard.

### Open, in order

1. The wall's contact never pauses long enough to recover: the Norman bodies take turns against one English body.
   Either the loss drain's breakpoint (a1, unsourced) or a sourced rule for when an assault wave draws off and the
   attacked line recovers is needed; safety_k alone makes the wall hold but exposes 2.
2. William's hazard over an all-day fight (chief_shield_k per-battle law applied per casualty).
3. The ground: the line on a flat crest; the lidar needs the line re-placed on the brow from a source.
4. The feigned flights (scripted 12:30, 14:30, 14:45) fire after the English have broken; they can only be judged
   once the wall lasts to the afternoon.

## Deep pass 3 (tag h3_, main 6b2794d, lattice body model default, 2026-12-06)

Baseline, local `battlesim eval --runs 24` (seeds 1-24) on 6b2794d: battle fidelity **66.8** (historical fidelity score
62.4), Normans 14/24, English army breaks in 2/24 inside 16:00-18:30 (median of the breaking seeds 11:52), William
killed in 8/24.

### What ends the battle on the lattice

The wall does break, but early, and in about half the seeds it is the Norman army that breaks first.

- **The Norman army breaks after William's death.** Seeds 1-8: the three English wins (s1, s6, s7) are exactly the three
  seeds where William is killed (10:47, 12:11, 11:38). In each, the Norman army breaks 3-35 min later (11:22, 12:14,
  11:41). `BSIM_DEBUG_ARMY`: the army's resolve falls from 1.13 to 0.6 when the chief falls, and the break threshold
  falls with it from 0.52 to 0.31, against a lost-or-fleeing share of 0.29-0.31 at that hour.
- **Why William dies.** `update_leaders` puts a leader who leads from the front with the body of his post that is
  **nearest the enemy**, and it does this every tick. William is posted with the centre's horse, which is 12 knight
  bodies. Each time a body draws off, he moves to the next one in contact. In seed 1 he was with 13 bodies by 10:47.
  His hazard per blow is the front-band loss share of the body he is with (`BSIM_DEBUG_LEADER`: p is about the loss
  fraction), so it adds up the front-band losses of every body he passes through. The cumulative shielded hazard
  was **0.70** by 10:47, and the unshielded hazard about 2.2. `chief_shield_k`'s share s = ln(1 - P_w) / ln(1 - P_f)
  is calibrated against P_f, the per-battle death chance of **one front-rank file**: about 20% of a winning front
  band dead (Krentz, GRBS 26, 1985; leader_risk.md 2-3), so P_f = 0.27 and -ln(0.73) = 0.31 for a whole battle.
  A file belongs to one body, so the law does not hold for a man who moves into the front of each body in turn.
  The earlier note that "per unit loss share of his body 0.5-0.85, below the law's 1.43" was right per body; the
  fault is the sum over bodies.
- **Melee exchange at the wall** (seed 1, `BSIM_DEBUG_MTERMS`, Steady front contacts): the Norman foot lose about
  2.2x as many men per engaged man-minute as the English (0.017-0.022 against 0.008-0.012 in seeds 1-4). The
  factors are the Normans' `deep_mass` (melee_mult 0.80 against the wall's 1.05, and melee_def 1.0 against 1.4),
  their packing (crowd 0.80), their lower cohesion and morale, and the slope (1.07 against 0.95). The casualty
  multiplier on the wall is 0.72 and on the Normans 1.00. In seed 1, ~490 of the 1,211 Norman melee casualties fell
  while the bodies were routing. The scenario plans 6 ranks of `deep_mass` for the Norman foot (conduct/hastings.md
  8.2); this was not changed.
- **The English break early on the east wing.** Seed 3, ps: E5 broke at 10:14 before a frontal charge by the Flemish
  knights 4 (`BSIM_DEBUG_CHARGE` p_break 0.107, s 0.56 after 25 min fighting the FF infantry). E3 broke at 10:18 to a
  flank charge (p 0.092). The rest of the east wing went at 10:34-10:49 and the west at 11:06-11:23. Army broken
  11:26. `broke_before_contact` against knights is a main English break mode: 2, 11, 6 and 4 events in base seeds
  1-4.

### Fix: `post_stay_k` (landed at 0, 131599e)

A leader who leads from the front stays with the body of his post he is with while it is still in the fight. "In the
fight" means not fleeing; for a mounted chief posted with horse, it also means horse. He picks the nearest body again
only when his own is out of the fight. A lord fought among his own household: WP II.17-18 has William among his
knights, with three horses killed under him. Stated this way, his hazard is the front-band loss of one body, which
is the quantity the chief_shield law is calibrated on. No new number.

| Hastings | base | post_stay_k 1 |
|---|---|---|
| 8 seeds (1-8) | 68.8, Normans 5/8, William lives 5/8 | 71.5, Normans 5/8, William lives 8/8 |
| 24 seeds (1-24) | 66.8 (hist 62.4), Normans 14/24, William lives 16/24 | 70.0 (hist 63.1), Normans 17/24, William lives 24/24 |

Levers re-tested on the lattice (8 seeds, base 68.8): recharge_k 64.9 (English 7/8), impact_rel_k 65.1, both 67.3,
hold_station_k + helpless_geo_k 63.5, safety_k 67.3. With post_stay_k (71.5): + cav_era_k 0.35 71.1,
+ safety_k 69.8, + respite_k 1 68.2, + recharge_k + impact_rel_k 69.1. None is better than post_stay_k alone.
All are inside 8-seed noise. The parked hold_station_k + helpless_geo_k flip is not worth gating on the lattice.

### Gate and flip (1bbe65d, post_stay_k 1)

The gate ran on 6b2794d with post_stay_k, local, seeds 1-24, paired.
- **15 x 24:** sum of per-battle deltas **+2.9** (threshold 16); suite mean 78.63 -> 78.83.
- **Per battle:** Hastings +3.2, Cowpens +2.1, Cynoscephalae -2.2, Thermopylae -0.8, Hydaspes -0.6, Cannae -0.4. The
  rest are within +-0.8, and Pharsalus, Pydna, Zama, Leuctra and Austerlitz are unchanged.
- **inv:** 0 on 15 x 1-4.
- **Realism audit** (`--cells`, 15 x 1-4): every paired suite delta is inside 2 se.
  - overlap +4.1 +- 9.9
  - xcross +1.6 +- 2.8
  - face +3.0 +- 8.6
  - face3_pct -2.9
  - holes -0.4
  - idle_off +0.25 +- 0.73
  - rout_thru 0.19 -> 0.06
- **Formation audit** (e398fd3 rules):
  - FAR 0.052 -> 0.052
  - CLUTTERED 0.051 -> 0.054; Hastings 0.082 -> 0.105, because the fight lasts longer
  - MISFACED 0.025 -> 0.025
- Flipped with a value-line-only tuning.rs patch.

### Open, in order

1. **The English still break too early.** With post_stay_k, the 24-seed English breaks are 2/24 in the window, with
   a median at about 13:20 and 7 seeds that never break. The east wing goes first, to the Franco-Flemish foot and
   then to `broke_before_contact` from the Flemish knights, both frontal (p 0.107 at s 0.56) and on the flank.
   `cav_era_k` 0.35 does not help (71.1 against 71.5 at 8 seeds). The levers are the wall's steadiness after 25 min
   of contact and the eastern overlap, which is deep pass 2's claim 2 (deployment frontage, not sourced).
2. **The Norman foot lose the exchange about 2.2:1** (see above). Check whether `deep_mass` (20 ranks, melee_mult 0.8)
   is the right formation for the Norman foot against a source; conduct/hastings.md 8.2 plans 6 ranks.
3. **Gyrth and Leofwine die in the morning.** They are leaders from the front of fyrd bodies with no household
   shield. Harold is not killed in any seed in his window.
4. The Norman army often breaks 20-70 min after the English army (victor_holds 0); this is harmless to the grade so
   far.

## Deep pass 4 (2026-12-07, main 40e127d; variants with BSIM_TUNE post_stay_k 1)

Nothing landed in the engine. Every number below is Hastings, seeds 1-24, local `eval --runs 24`. The reference
is post_stay_k 1 (ps): 70.0, hist 63.1, Normans 17/24, English break median 16350 s (about 13:17), 2/24 in
16:00-18:30. Neutral variants spread about 66.5-71.5, so only changes beyond about +2 are worth a gate.

### How the English bodies leave the line (ps, 24 seeds, `--events`)

- 123 `broke_before_contact` and 143 `rout` events for English bodies. Break-before is close to half of all exits.
- `BSIM_DEBUG_CHARGE`, 24 seeds (ps + charge_lock_k, below). The 102 English break-befores were 51 frontal, 25 flank
  and 26 rear. The 726 frontal tests at steadiness >= 0.7 give 7.3 expected breaks over 24 seeds, about 1% a test.
  Most break-befores fall on bodies already worn below s 0.55, or on bodies taken in flank or rear. **The knights'
  test is the last straw, not the cause.**
- The first flank or rear charge on the English in each seed hits an **interior** body (E3, E4, W2, W3 or the
  housecarls), not an end body. So a gap has opened in the line.
- With hold_fwd_k (below), the east-end bodies E6 and E5 rout first, by morale, at 10:40-11:45 in 18 of 24 seeds.

### Traced cascade (seed 4, ps + charge_lock_k)

1. **E5 walks off its station.** From 09:53 to 10:53, Fyrd (eastern shires) 5 moves from (1264,500) to (1303,522).
   That is 49 m east and 19 m down the slope, all in movement_phase while its act is Moving. A temporary per-phase
   position probe gave lattice -17 m and melee -12 m against movement +49 m. The `BSIM_DEBUG_MV` destinations lie
   1-5 m ahead along its facing (118-124 deg). This is `barred_act` closing (deep pass 2 claim 1), with
   `dir = to` when the foe is more than 60 deg off its front: the body walks along the line toward the
   Franco-Flemish foot. The move opens the gap at E4, which takes the first flank charge at 10:28, and leaves E5
   standing 18 m in front of E6.
2. **Leofwine dies at 10:28.** The subordinate shock takes E6 from morale 0.76 to 0.60 in one tick. The 0.15 is
   unsourced (BATTLE_TODO).
3. **E5 routs at 10:55.** Its flight starts 4 m inside E6's ranks. `router_pass_k` (share 0.43) holds E6's
   cohesion at 0.58, down from 0.96, in one tick, and E6 routs at 11:07.
- Over 24 seeds, fugitives passing through cost English bodies 59 cohesion units (88 hits above 0.2). 55% of that
  falls within 90 s of the fugitive body's own rout.

### Draft mechanisms (not landed; saved in /tmp/claude-0/h4_run/drafts_with_debug.patch)

| Variant (with post_stay_k 1) | Fidelity | Normans | English break median |
|---|---|---|---|
| ps | 70.0 | 17 | 16350 s |
| + charge_lock_k 1 (a body face to face with a formed enemy within 2 x bout_step_m is 'locked' at the break-before test; charge_nerve.md R8, Sabin JRS 90 stand-off) | 69.9 | 16 | 15060 s |
| charge_lock_k 1 alone (base 66.8) | 66.6 | 12 | 11520 s |
| + hold_fwd_k 1 (a Hold shield body closes only on a foe within 60 deg of its front) | 68.1 | 19 | 12990 s |
| + charge_lock_k + hold_fwd_k | 69.9 | 21 | 17940 s |
| + close_reply_k 1 (a body at close counts as replying for the unanswered-fire term) | 69.9 | 20 | 17040 s |
| + hold_station_k 1 (parked) | 65.0 | 19 | 14700 s |
| + fug_room_k 1 (a fugitive body's turn does not swing its footprint into a formed friend; draft_fug_room.patch) | 69.1 | 15 | 12870 s |
| fug_room_k 1 alone (base 66.8) | 65.8 | 16 | 12810 s |

- charge_lock_k cut English break-befores only from 123 to 102.
- Keeping the wall on station (hold_station_k, hold_fwd_k) makes the Normans win more but does not make the
  English last. The east end then routs by morale instead.

### Sensitivities (diagnostic only; these are not fixes and must not be flipped)

| ps + charge_lock_k, plus | Fidelity | English break |
|---|---|---|
| break_before_k 0 | 69.3 | English win 17/24 |
| router_pass_k 0 | 72.8 | 5/24 in window, median 14:19, Normans 12 |
| m_loss_k 0.02 | 70.4 | |
| m_unanswered 0.015 | 72.5 | 3/24 in window |
| m_contagion_shock 0 | 71.3 | |
| m_flank and m_rear halved | 69.9 | |
| Norman lines rescaled onto 673-1331 (no overlap; a DIAGNOSTIC scenario) | 68.8 | English win 14/24 |

- The east-end overlap is not the cause. Without it the English win more, and they still do not break in the
  window.

### Lead 2 (Norman foot formation)

No source gives the Norman foot's order. WP II.17 (secondary line "pedites ... firmiores et loricatos") and
popular summaries (English Heritage, warfarehistorynetwork) give only the three lines: archers, mailed foot,
horse. `deep_mass` at 4 ranks against `shield_wall` is a scenario choice the sources do not decide, so it was not
changed.

### Open, in order

1. The long fight lacks the historical asymmetry: the English should endure attack after attack with slow losses
   and break late, all at once. In the sim both sides' morale wears down at a similar rate, and the result is
   either an early English break or a Norman defeat. The two strongest levers are pass-through disorder at a
   fugitive's rout onset and the unanswered-fire drain on the wall. Both are adopted, sourced mechanisms, so the
   next step is to check their geometry and inputs, not their size:
   - a fugitive body turned as a rigid 35 x 7 m bar sweeps into its neighbours (fug_room_k, which stops the
     swing, was 69.1, so the onset hits are mostly real passage);
   - `can_reply` is false for an axe-less fyrd body under arrows.
2. The barred_act walk along the line (`dir = to` off the front) opens interior gaps. Stopping it alone does not
   help.
3. Leaders: the 0.15 subordinate death shock (unsourced) drives wing cascades. Harold is never killed in his window
   because the housecarls are rarely worn by 15:30.

## Deep pass 5 (2026-12-07, main 52dd9f0; variants with BSIM_TUNE post_stay_k 1 unless marked "defaults")

The question was why the English shield wall does not stand from about 09:00 to dusk (William of Poitiers: the
English stood "uelut humo affixa", and "Languent Angli" only late; Florence: from the third hour until nightfall).
Hastings, seeds 1-24, local `eval --runs 24`. Reference ps (post_stay_k 1): 70.0, hist 63.1, Normans 17/24, English
break in 16:00-18:30 in 2/24, 7 seeds never.

### What drains the English bodies (ps)

- Drain table before routs (24 seeds, `--events`): loss 32%, unanswered fire 28%, push/shock/breach 14%,
  supp 7%, fatigue 7%, flank 6%, army 4%, contagion 2%.
- Unanswered fire, split by cause (temporary `BSIM_DBG_UN` probe, seeds 1-8). The unanswered share counts the
  body-ticks in which `incoming_tick > 0 && !can_reply`, or the `helpless_k` packed share:

  | Situation | Share |
  |---|---|
  | Under fire, nearest enemy 60 m or more off | 51% |
  | Under fire, nearest enemy 20-60 m | 30% |
  | Under fire, nearest enemy 5-20 m | 8% |
  | Under fire, nearest enemy under 5 m (a lull) | 3% |
  | Helpless (packed in melee) | 9% |

  So the term is the Norman archery at range with no one near. The fyrd's thrown axes (range 20 m, 2 each for 0.2 of
  the men) and the stones and javelins William of Poitiers lists ("iaciunt cuspides ac diversi generis tela,
  saevissimas quasque secures et lignis imposita saxa") are thrown at men who come close. They cannot answer bows at
  60-150 m, and the sources give the English hardly any archers. **`can_reply` is right for this fire; the input
  is not the bug.** `close_reply_k` (pass 4) could not help: lulls are 3% of it.
- The fire is light. The median `incoming_tick` is 0.038 expected casualties a tick per body, about 1 man a minute
  from 475 (0.2%/min). It still draws the full flat `m_unanswered` (0.03/min, the loss drain at 1%/min), and the
  recovery under fire is a quarter of `m_recover`. The archers shoot all day (resupply, 9 loads a man [D] in the
  scenario): unanswered body-ticks per hour over 8 seeds are 12.0k at 09h, then 5-9k each hour to 16h.
- Morale traces (`BSIM_DEBUG_MOR`, ps). Seed 2, Fyrd (eastern shires) 6, in contact with the Franco-Flemish foot:
  morale goes from 0.894 at 09:57 to 0.23 at 10:55, about 0.011 a minute. That is the loss term alone (loss rate
  about 0.4%/min), with nothing recovered at close (`contact_rec_k` 3). The body routs at about 22% down. Seed 1,
  Fyrd (western shires) 5, out of contact and quiet: 0.69 to 0.90 in 4 minutes.
- **Result.** A fyrd body in one continuous contact breaks after it loses about 20-25%. Across the army the English
  dead are about 10-12% (history: 39-65%). The wall does not wear down evenly. It peels from the bodies with the
  most contact, often the east end against the Franco-Flemish overlap.

### Fugitives passing through friends: a bug in router_pass_k's share

A temporary `BSIM_DBG_RP` probe (ps, seeds 1-8) logged every pass-through hit above 0.02. It compares the cohesion
taken with what the area the two footprints share would give (`Obb::overlap_area` / friend area x crowd):

| Bodies hit | Old share (cohesion units) | Area share | Hits > 0.2 (old) |
|---|---|---|---|
| English foot | 18.9 | 0.9 | 35 |
| Norman foot | 24.1 | 2.7 | 41 |
| Norman horse | 13.7 | 0.4 | 18 |

- The old share is (router width / friend width) x (SAT overlap / friend depth). When a body routs beside a friend
  in a continuous line, the separating axis of the overlap is the LATERAL one. So lateral metres are divided by the
  friend's depth (7 m for 8 ranks).
- Example (seed 2): Fyrd (eastern shires) 3 (35.8 m wide) routs beside E4 (41.7 m). The old share is 0.86, which
  puts E4's cohesion at 0.14. The two footprints share 13% of E4's ground.
- **router_geo_k** (landed at 0): the share is the area common to the two footprints over the friend's footprint,
  x the same crowd factor. A front or rear passage across the friend's whole width gives the old value.

### The subordinate leader's shock

- **lead_size_k** (landed at 0): a subordinate leader's loss (killed, fled or wounded; not the chief) takes the size
  in morale_cohesion.md 9.1: "Leader killed or wounded: cohesion drop 0.10, and an immediate morale loss of 0.05".
  news_shock applies its x (1.3 - 0.6q) and the sight weighting as before.
- The old size is the caller's 0.15, 0.25 or 0.05 on morale and 0.4 x that on cohesion, with no source.
- For a fyrd body (q 0.5), morale goes from -0.15 to -0.05 and cohesion from -0.06 to -0.10.

### Results (24 seeds)

| Variant | Fidelity | Hist | English win | In window | Break median | Never |
|---|---|---|---|---|---|---|
| ps | 70.0 | 63.1 | 7 | 2 | 13:46 | 7 |
| ps + router_geo_k | 69.6 | 62.9 | 8 | 1 | 14:46 | 8 |
| ps + lead_size_k | 68.8 | 62.9 | 8 | 1 | 13:21 | 8 |
| ps + both | 70.4 | 64.1 | 10 | 3 | 14:40 | 9 |
| ps + hold_fwd_k (pass-4 draft) | 68.1 | 62.7 | 5 | 2 | 13:12 | 5 |
| ps + both + hold_fwd_k | 68.9 | 63.0 | 6 | 0 | 13:55 | 6 |
| defaults (base 66.8) + router_geo_k | 66.0 | 60.6 | 11 | 0 | 13:00 | 10 |
| defaults + lead_size_k | 64.4 | 59.9 | 13 | 0 | 12:43 | 13 |
| defaults + both | 67.2 | 62.7 | 14 | 3 | 13:23 | 14 |

(Break median and window are counted over the seeds that break; clock from the 08:45 start.)

- All of these lie inside the spread of neutral variants (about +-2.5).
- router_geo_k moves the English breaks later: under ps none comes before 12:57, against 11:26 under ps alone. More
  seeds then never break.
- Fixing the pass-through bug does not make the wall endure. Pass 4's router_pass_k 0 (72.8) was within the same
  spread.
- hold_fwd_k was not landed: it was worse again.

### Landed

- 9b71e33: `router_geo_k` and `lead_size_k` in the engine at 0. Insert-only; `eval --json` over 15 battles x 4
  seeds is byte-identical to main.
- A gate of both together at defaults (15 x 24 paired, inv, audits) is running. Its results will be added here.

### Open, in order

1. **Endurance is the loss drain at close.** Under `contact_rec_k` 3 a body at close recovers nothing of its
   losses. So a fyrd body in one continuous contact breaks at about a fifth down. The English then break at a
   tenth of the army dead, against the 39-65% the sources give.
   - What the sources describe is attacks "with sallies and different movements" against men who endured.
   - Next, measure per English body the share of 09:40-16:00 spent at close, and the spells between contacts. Then
     check whether the Norman bodies pull back between assaults (`repulse_k` re-forming) often enough to give the
     wall the quiet in which its morale comes back. The quiet recovery is fast (0.69 to 0.90 in 4 min), but the
     archery that goes on all day keeps the wall "under fire" and holds that recovery to a quarter.
   - `respite_k` 1 was 68.2 (pass 3). `respite_k` 2 has not been run at Hastings.
2. The archers' day: 24 arrows carried and 9 loads more in the carts [D] let the Norman archers shoot in every
   hour. The scenario note means them to shoot again "in the last phase" (WP II.21-22, Wace). Whether the fire
   between the assaults is sourced is a scenario question, not an engine one.
3. Leaders, as before: Gyrth and Leofwine die in the morning, and Harold not in his window.

## Deep pass 6 (2026-12-09, main d10f1a1 -> 3182683; "defaults" = the engine before 70fa4d7, "cand" = with `scripts/gate/candidate_g1ft.json`, which 70fa4d7 made the defaults)

The question, as in passes 4-5: why the English wall breaks at a median of about 13:20 when the sources have it
standing from the third hour to dusk (William of Poitiers, Gesta Guillelmi II.17-25; Florence of Worcester,
"from the third hour until nightfall"). Hastings, seeds 1-24, local `eval --runs 24` unless marked. References:
defaults 66.8 (hist 62.4, English win 10/24), cand 68.6 (hist 63.6, English win 6/24, English break in the
16:00-18:30 window 2/24). Neutral variants spread about +-2.5, as in pass 5.

### Trace: what takes a fyrd body down (cand, seed 1)

- English side, drain while engaged before routs (`--events` summary): loss 27%, unanswered fire 21%, army 24%,
  push/shock/breach 9%, supp 7%, fatigue 5%, flank 4%, contagion 3%.
- The "army" column is not the side's demoralization: `BSIM_DEBUG_ARMY` shows the English `demor` at 0.000 all
  day under the current army rule. It is the leader-loss news (`leader_lost_shock` logs into column 5).
- `BSIM_DEBUG_MOR` on Fyrd (eastern shires) 2 (Leofwine's wing): morale 0.894 at 09:43 falls by the loss term at
  about 0.005/min once the Franco-Flemish foot close (contact_rec_k 3: nothing recovered at close), to 0.74 at
  10:21. Then two steps that are not attrition: -0.055 at 10:23 (Leofwine wounded, 10:22) and -0.157 at 10:27
  (Leofwine killed, 10:26). The body is at 0.52 by 10:27 and routs at 10:44. E5 and E6 rout at 10:58 and 11:12.
- So in this seed half the east wing's morale loss before its first rout is its earl's wounding and death, and
  the earl dies within half an hour of his wing's first contact. The scenario's window for Leofwine is 13:00-17:30.

### Why the earls die so early: the leader's armour factor never applied in melee (bug)

- The leader-risk rule (combat.rs, `leader_risk_k`) scales the hazard of a front-rank leader by his own armour
  against the blow that wounds his men: `defeat_prob(pen, his) / defeat_prob(pen, theirs)`. It reads `hit_pen`,
  the penetration of the hit being applied.
- Only `apply_hit` (missiles, artillery) sets `hit_pen`. Every hand-to-hand loss (the melee pair, the press, the
  impact, the pursuit cut-down) calls `casualties()` with `hit_pen` -1, so the factor was 1 for every melee loss:
  a leader in the front rank died at his front-rank men's rate whatever his harness.
- Second, `mine` (the leader's protection) is the best protection of the unit types **in his own command**. The
  rule's note says "A commander wore the best harness his army had" (Plut. Alex. 32; Henry V and his lords at
  Agincourt). For an earl commanding only shire fyrd that is the fyrd's (no mail: `fyrd_shire` armour_cover 0).
  The mailed English were the household men (Abels [V]: "only men of substance would have been able to afford
  mail shirts"), and the Bayeux Tapestry shows Gyrth and Leofwine in hauberks where they fall ("Hic ceciderunt
  Lewine et Gyrd fratres Haroldi regis" [S]).
- **`lead_harness_k`** (landed at 0, 3182683): 1 = the hand-to-hand losses carry the `melee_pen` of the
  hardest-hitting formed enemy in contact with the body (the same `unit_types` field `apply_hit` reads for
  melee); 2 = also the leader's protection is the best in his army. No new number.
- Effect (`BSIM_DEBUG_LEADER`, cand seed 1): Leofwine's hazard per man lost in the front band 0.0123 -> 0.0057
  (Franco-Flemish melee_pen against fyrd vs huscarl protection), and per arrow hit 0.0029 -> 0.0014. In seed 1 he
  still falls at 10:26: the same random draw lies under both hazards.
- Default 0: `eval scenarios/*.json --runs 4 --json` byte-identical to main (cmp). `cargo test --release`: all
  pass except the known `fmath_guard` failure (six `hypot` lines of obj_done_k/sup_mutual_k/sup_cycle_k, a handoff
  in WORKSTREAMS.md; none of them mine).

### Screens (24 seeds)

| Variant | Fidelity | Hist | English win | Break in window | Gyrth in window | Leofwine in window | k_long_assault |
|---|---|---|---|---|---|---|---|
| defaults | 66.8 | 62.4 | 10 | 8% | 4% | 8% | 17% |
| cand | 68.6 | 63.6 | 6 | 8% | 13% | 0% | 33% |
| cand + unans_harm_k 1 | 68.4 | 63.1 | 9 | 4% | | | 33% |
| cand + fire_harm 1 | 68.7 | 63.6 | 7 | 13% | 8% | 4% | 29% |
| defaults + unans_harm_k 1 | 64.3 | 60.8 | 16 | 0% | | | 8% |
| defaults + fire_harm 1 | 64.4 | 61.3 | 13 | 0% | | | 4% |
| cand + lead_size_k 1 | 67.6 | 62.7 | 9 | 4% | 13% | 0% | 29% |
| cand + router_geo_k 1 | 70.1 | 64.2 | 3 | 13% | 17% | 8% | 38% |
| **cand + router_geo_k + lead_size_k** | **71.2** | **64.2** | **4** | **13%** | **17%** | **0%** | **46%** |
| defaults + router_geo_k + lead_size_k | 67.2 | 62.7 | 14 | 13% | 13% | 13% | 29% |
| cand + lead_harness_k 1 | 68.9 | 63.9 | 7 | 13% | 13% | 0% | 38% |
| cand + lead_harness_k 2 | 69.2 | 64.5 | 7 | 13% | 4% | 4% | 38% |
| defaults + lead_harness_k 2 | 66.8 | 62.4 | 12 | 4% | 4% | 8% | 25% |
| cand + lead_harness_k 2 + lead_size_k | 69.4 | 63.5 | 7 | 13% | 4% | 4% | 38% |
| cand + lead_harness_k 2 + lead_size_k + router_geo_k | 69.7 | 63.7 | 3 | 8% | 17% | 4% | 33% |
| defaults + the same three | 64.9 | 61.4 | 18 | 0% | 0% | 8% | 29% |
| cand + respite_k 1 | 69.1 | 63.5 | 9 | 8% | 8% | 25% | 50% |
| cand + respite_k 2 | 66.8 | 61.7 | 6 | 8% | 0% | 0% | 17% |
| cand + respite_k 2 + router_geo_k + lead_size_k | 70.4 | 63.4 | 6 | 0% | 13% | 13% | 63% |

(Blank: not printed by that run's summary. "In window" = the share of the 24 runs passing that checkpoint.)

- Only `router_geo_k` + `lead_size_k` on the candidate set is beyond the neutral spread (+2.6); the median
  `en_breaks` value (army-break time over the 24 runs) moves from 13650 s to 20580 s, 12:32 -> 14:28 on the clock. On the old defaults the same pair is +0.4, with the English winning
  14/24 (William still dies there without `post_stay_k`).
- Scaling the unanswered-fire drain by its harm (`unans_harm_k`, `fire_harm`) changes nothing on cand and costs
  2.5 points on the old defaults, where the Normans already lose: making the wall harder to wear only moves the
  win to the English. Pass 5's reading stands: `can_reply` is right for archery at range, and the term is not
  what decides the break time.
- `lead_harness_k` alone is inside the noise. It halves the earls' hazard, but the brothers still fall outside
  their window in most seeds: Gyrth in window 4-17% across all variants, Leofwine 0-25%.
- `respite_k` 2 is worse (-1.8), level 1 neutral. With router_geo_k + lead_size_k, level 2 keeps the fight going
  (k_long_assault 63%) but no English break falls in the window.

### Gate (router_geo_k 1 + lead_size_k 1, on the new defaults)

`scripts/gate/gate.sh` from a frozen worktree at 3182683 (main with 70fa4d7's defaults), variant
`{"router_geo_k":1,"lead_size_k":1}` against the defaults on the same seeds, 15 battles x seeds 1-24:

```
  leuctra         79.1 ->  73.9   -5.2
  agincourt       84.4 ->  81.0   -3.3
  cynoscephalae   79.5 ->  77.7   -1.8
  zama            80.9 ->  79.6   -1.3
  marathon        86.0 ->  85.4   -0.6
  thermopylae     89.1 ->  88.7   -0.4
  austerlitz      75.6 ->  75.2   -0.4
  waterloo        81.5 ->  81.3   -0.2
  pydna           82.8 ->  82.8   +0.0
  cannae          75.5 ->  75.7   +0.2
  gaugamela       83.5 ->  83.7   +0.2
  hydaspes        75.5 ->  76.0   +0.5
  pharsalus       81.1 ->  83.1   +2.0
  cowpens         69.9 ->  72.0   +2.0
  hastings        68.6 ->  71.2   +2.6
  SUM -5.6   mean 79.5 -> 79.2
```

- Score: passes (sum -5.6 inside +-16; the target, Hastings, up 2.6).
- The running sum was -21.5 after seeds 1-4, -13.9 after 8, -8.4 after 16: Agincourt and Leuctra, the two battles
  that flip winners by seed, carry most of it.
- Agincourt, 8 seeds (frozen binary): defaults 86.8 (English 8/8), router_geo_k alone 84.7 (French 1/8),
  lead_size_k alone 86.5, both 78.8 (French 4/8). The French there are held to defeat partly by the two oversized
  shocks: fugitives disordering a whole neighbour beside them (the 5-20x share pass 5 found) and a lord's death
  taking 0.15 morale. With both at their sourced size the French battles hold longer. Agincourt has no owner in
  WORKSTREAMS.md; it is a handoff (what should break the French divisions, if not these).
- Invariants (`battlesim inv`, 15 x seeds 1-4): 0 runs with violations.
- Realism audit (`--cells`, outlines on, 15 x seeds 1-4; change, then 2 standard errors): beyond noise are
  `xself` +1.92 (2se 1.46) and the raw facing counts `face_n` +29.7 (23.3), `face2_n` +28.6 (22.3), `face3_n`
  +19.7 (18.2). The facing shares are flat (`face_pct` +1.1, 2se 13.6; `face2_pct` +1.6; `face3_pct` +0.3), and
  the count rises are spread over the battles that ran longer under the variant (Zama +7.5, Leuctra +5.9,
  Austerlitz +5.7, Agincourt +5.1, Cannae +4.4): more body-snapshots, not a larger share facing wrong. `xself`
  rises at Austerlitz (2.71 -> 3.48) and Leuctra (0.47 -> 1.18); not traced. Everything else inside noise
  (holes +2.1, 2se 3.2; spread -8.6).
- Formation audit, fault shares: FAR 0.037 -> 0.042, CLUTTERED 0.039 -> 0.042, MISFACED 0.022 -> 0.025
  (Hastings MISFACED 0.110 -> 0.137: the wall stands longer, so more Hold minutes are counted).
- **Not flipped.** Score and invariants pass; the realism audit has `xself` and three count counters worse beyond
  twice their seed error, so under the rule ("no counter worse beyond its noise") the two switches stay at 0.

### Open, in order

1. **The wall still breaks too early.** The best set (router_geo_k + lead_size_k) moves the break from about
   12:30 to 14:30, not to 16:00. No screen here put more than 13% of English breaks in the window. Every lever on
   the English (drain sizes, leader armour, respite) also makes the Normans lose in some seeds: on the old
   defaults the same switches give the English 14-18 wins of 24. The historical asymmetry (the attackers come on
   all day; the wall wears slowly and breaks at once) is not a single term. Pass 5's measurement is still owed:
   the contact duty per English body and the length of the quiet spells between Norman assaults.
2. **The brothers' deaths.** `lead_harness_k` halves the earls' melee hazard (their own armour now counts), but
   Gyrth in window stays 4-17% and Leofwine 0-25% over all variants: they are mostly killed before 13:00 because
   their wings are in contact from 09:50. The window (13:00-17:30) assumes they fell in the long middle of the
   fight; whether the Tapestry's order supports that is a grading question.
3. **The barred_act closing step** (lead 1 of the brief) was not re-run: pass 4's `hold_fwd_k` was worse
   (68.1 against 70.0), and its effect sits inside the same spread.
4. **The Norman foot's melee exchange** (2.2:1 per engaged man) is S4's area (melee exchange inputs): not touched.
5. Handoffs: Agincourt (French held to defeat by the oversized pass-through and leader shocks); Leuctra -5.2 and
   its `xself` rise (S6).

### Landed in this pass

- 3182683: `lead_harness_k` at 0 (the leader armour factor in melee; an army's best harness). Byte-identical at 0.
- Gate run for `router_geo_k` 1 + `lead_size_k` 1 (pass 5's unfinished gate): passes score and invariants, held
  by the realism audit. Raw outputs not in the repo (session scratch).

## Build-it-right pass (2026-12-09, C2; main 0e90ad5 onward)

Under the adoption rule of 2026-12-09 (WORKFLOW.md: a switch goes on when it is right; micro test, then a 15 x 2
smoke). The `eval` subcommand is refused in this session's worktree (its isolation guard reads it as shell `eval`),
so each smoke here is `battlesim run --seed N --inv` (the `--inv` flag on `run`, added in 9fddeac, prints the
invariant log as `battlesim inv` does), paired against the same build without the change. Effects are given as
checkpoint passes weighted A = 2, B = 1 over the battle's total. The coordinator's tracker measures main's
fidelity after the flips.

### 1. Why the wall held on the real ground: not the ground

- Hastings seeds 1-2 on main 0e90ad5 with the lidar ground: s1 English win (Norman army breaks 14:41), s2 Norman
  win (English break 12:46). The same build with the pre-fcdd3fe Gaussian ridge: English win in both (Norman
  break 17:54 and 13:31, William killed in s2). On main's defaults the real ground does not make the wall hold.
- The real ground gives the Normans no uphill fight at the wall in the centre: the abbey's terraced hilltop rises
  south of the line (x 1000, y 500: 82.5 m; x 1100, y 525-550: 85.7 m), so the Norman foot that reach the wall
  stand level with it or above it. The steep ground is the fall below (81 m at y 625 to 63 m at y 775) and a
  hollow before the west wing (x 700: 70.7 m at the line, 64.3 m 25 m in front).
- The fight is decided by the per-man exchange (`BSIM_DEBUG_MTERMS`, s1 to 13:00, means over melee ticks): the
  Norman foot lose 0.035 men a tick against the fyrd's 0.019-0.021, about 2.2:1 per engaged man-minute (the run
  summary's melee lethality: Normans 0.0189, English 0.0081). The factors that differ:
  - the casualty multiplier on the struck body: English 0.75-0.87, from the shield_wall `melee_def` 1.4 (x 0.71),
    against the Normans' 1.0-1.15 (deep_mass 1.0, flanks);
  - the Norman strikers' cohesion 0.77-0.82 against the English 0.97-0.98 (movement disorder is 48% of the
    Norman cohesion lost before routs);
  - the slope term: at the first contacts on the west wing it stood at its clamp (fyrd 1.3, Bretons 0.7, a 1.86
    kill ratio from the ground alone); over the day its mean is 0.93-1.07.

### 2. slope_phys_k: flipped on (9d201c3)

The old term multiplied blows and shove by 1 + 2 dz/dist between the centres, clamped 0.7-1.3, with no source
(constants_audit X-14, rates_audit X16). `slope_phys_k` 1: the shove is the file's leaning push plus or minus
the men's weight along the grade, x max(0, 1 + (65 kg + load) g sin(theta) / 457 N) (Fruin's 1,370 N for three
men leaning, the depth_phys_k figure); the blows are not scaled (Vegetius 3.13 gives only the direction). Horse,
beasts and cars take the man's ratio (no figure for a horse's push on a grade; 855782b). For a man carrying
28 kg on a 10% grade the factor is 1.20 / 0.80, the old law's size: what changes is that the blows no longer
carry it, and there is no clamp.

- Micro test `tests/slope_phys.rs`: on a 10% grade the blows are 1 and the shove 1.199 / 0.801, as derived.
- Hastings s1-2 with it (before the shield-wall removal): Normans win both. The English break at 17:33 (inside
  the 16:00-18:30 window) and 13:49 (was 12:46).
- Smoke 15 x 2 (frozen build at 9fddeac, horse still exempt): inv 0 in 30 runs; passes 1513 -> 1489 of 1984.
  Traced movers:
  - Waterloo s1 -11: three squares broken by the French horse, whose shove up the ridge had lost the old
    0.7-1.0 while horse was exempt. Giving horse the man's ratio fixes it (Waterloo s1-2: 141 -> 141 of 174).
  - Agincourt s2 -9 and Cannae s1 -5: the old term there averaged 0.996/1.004 and 0.978/1.022 over all melee
    ticks (s2), so these are seed-path flips of bimodal battles.
  - Leuctra s2 +7 (now a Boeotian win).
  - Thermopylae -5/+2: the Greeks fought above the Persians there (old term mean 1.07, up to the clamp).
- cargo test --release: all pass.

### 3. The shield_wall fudge removed (15265a5)

`shield_wall` target_mult 0.85, melee_def 1.4 and missile_def 1.6 are now 1.0 (fudge_inventory C, HIGH,
"Hastings"; no source, D-12). The shield is already in the unit type's protection (fyrd_shire: shield_share
0.71, the wall's edge-to-edge round shields), so the formation counted it twice.

Paired, seeds 1-2:
- Hastings: the exchange is about 1:1 per engaged man. s1 changes from an English to a Norman win (English break
  13:06); in s2 the English break moves from 12:03 to 11:33.
- Agincourt s2: English -> French win.
- inv 0.

The wall now breaks too early (open item 1).
