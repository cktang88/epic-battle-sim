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

## Sources read for this report

- Florence (John) of Worcester, 1066, translation at saxonhistory.co.uk/Battle_of_Hastings_1066AD_Florence_of_Worcester.php
- Primary extracts (ASC D/E, WP, Carmen, Henry of Huntingdon, William of Malmesbury) at dot-domesday.me.uk/hastings.htm
- WP density passage: penelope.uchicago.edu/~grout/encyclopaedia_romana/Britannia/anglo-saxon/hastings/shieldwall.html
- Historic England, Battlefield Report: Hastings 1066 (1995), via search extract; English Heritage battlefield
  description page (no flank detail)
