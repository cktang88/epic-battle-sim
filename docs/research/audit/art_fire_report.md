# Artillery fire control: how much fire is put down (`art_husband_k`, doctrine `guns_on_troops`)

Follow-on to graze_report.md, which found that per-ball roundshot lethality at Waterloo is in line with the
trials and the excess is volume: ten Allied batteries fire their whole stock at d'Erlon's waiting columns at
~1,250 m in the first 90 minutes.

## 1. What the sim did (Waterloo seed 1, BSIM_DEBUG_FIRE)

- Guns open at the full battle rate (1.3-1.5 rounds a gun a minute) at any target inside max range, and hold
  nothing back. Every battery with a stock of 140 (6-pdr) or 120 (9-pdr) rounds a gun fired it out:
  Sandham 960 roundshot + 200 case, Krahmer 1,120 + 240, Bijleveld 1,110 + 240 (8-gun batteries).
- The 54e/55e column at ~1,250 m took 3,024 balls between 11:34 and 13:00 (925 casualties).
- Day total, all batteries, both sides: ~47,300 rounds.
- Target choice: nearest body in the fire arc (score = distance + 1.5 x lateral excess; cavalry inside 300 m
  x0.6; artillery x1.3 for non-gun shooters only). Batteries duel batteries freely.

## 2. Sources

| Figure | Value | Source | Mark |
|---|---|---|---|
| Wellington's order to the artillery at Waterloo | "not to engage with artillery, but to fire only when bodies of troops came under their fire. It was very difficult to get them to obey this order"; Bloomfield, who carried it to every battery: obeyed but once (the Duke ordered Sandham arrested for a shot at a French gun; the culprit was Mercer); "the order to fire upon bodies of troops approaching was literally obeyed" | Duncan, History of the Royal Regiment of Artillery II (1873), App. A pp. 452-454 | [V] |
| Economy of ammunition | Frazer to Mercer: "remember the Duke's orders ... and to economise our ammunition" | Duncan II p. 461, quoting Mercer | [V] |
| Long-range practice | Mercer: "I ventured to disobey orders, and open a slow, deliberate fire at the battery" | Mercer, Journal of the Waterloo Campaign I (1870) pp. 301-302 | [V] |
| Ammunition with the guns | 9-pdr brigade: 116 rounds a gun (70 round shot, 34 spherical case, 12 case) with gun and waggon; 84 in each of two reserve waggons (Peninsula establishment) | Duncan II ch. XX pp. 343-344 (Cairnes's 9-pdr field brigade, 1813) | [V] |
| | "only fifty rounds a-gun (the number in the limbers)"; one waggon a piece and one spare a division | Mercer I pp. 160-161, 265 | [V] |
| | Ammunition waggon loads (light 6-pdr 156, heavy 6-pdr 120 rounds) | Adye, Bombardier and Pocket Gunner (1804), "Ammunition" (OCR) | [V] |
| Expenditure at Waterloo | British artillery 10,400 rounds; Sandham's brigade 1,100; Whinyates's troop 309 shot, 236 spherical case, 15 case, 52 rockets | Duncan II p. 438 (Wood to Macleod, 3 July 1815) | [V] |
| | Mercer: "we must have fired nearly 700 rounds per gun" (his own estimate, the night after; most at close range on cavalry) | Mercer I | [V] |
| | ~42,000 rounds by both sides | ageofrevolution.org (Waterloo cannonball); no method given, no second source found | [S], unverified |
| Effective range | 6-pdr 550-825 m, 9-pdr 725-825 m, 12-pdr 640-825 m, 3-pdr 400 m | napoleonguide table (artillery.md S1) | [S] |
| Rate of fire at long range (laying on the observed graze, smoke clearing) | Scharnhorst, Handbuch fuer Officiere I (1787) sec. 136-137: long-range hits assume "one knows the distance or can observe the shots precisely" (Fraktur OCR, rates not legible) | archive.org bub_gb_PaQ6AAAAcAAJ | [V] partial |
| Hughes, Firepower / Open Fire rates; French Aide-Memoire; Mueller on rate | -- | Firepower on archive.org is lending-only; Gutenberg (Adye, Artillerist's Manual) returned 503 | searched, not found |

The day's expenditure (10,400 rounds from ~78 British guns, ~133 a gun; Sandham ~183 a gun) is about the stock
carried with the guns: a battery's ammunition had to last the day, and the order was to spend it on troops coming
under fire, not on guns or distant bodies.

## 3. Mechanism

Doctrine `guns_on_troops` (set in the `british_line_1815` preset, from Wellington's order) with Tuning
`art_husband_k`:

1. **No counter-battery**: the battery leaves enemy artillery out of its target choice.
2. **Husbanding**: on a body beyond the piece's effective range that is not coming on toward the guns (closing
   speed <= 0.3 m/s), roundshot and shell are fired no faster than (rounds left a gun) / (minutes of daylight
   left, floor 30). On a body approaching, or inside effective range, the full battle rate. Effective range is
   read off the weapon's own table: where the hit chance falls to half the point-blank chance (6-pdr ~720 m,
   9-pdr ~800 m, 12-pdr ~900 m, 3-pdr ~550 m; S1: 550-825, 725-825, 640-825, 400 m).
3. Case shot is never husbanded.

Not done: a general husbanding rule for every army (the French grand battery bombarded the ridge for its
preparation and drew on the reserve park; tried as a general rule it took the French bombardment away too:
Wellington's losses 0.154 -> 0.073 at 4 seeds), and a general long-range rate from laying on the observed graze
(no legible source for the seconds it costs; the time of flight 3-4 s and smoke drifting clear at the wind speed
add little to a 40 s cycle).

## 4. Result

Waterloo seed 1: the 54e/55e column at ~1,250 m takes 88 balls before 13:00 (was 3,024) and 27 casualties (was
925); the day's expenditure of all batteries 31,300 rounds (was 47,300; the British, KGL and Hanoverian batteries
12,400, was 15,600; Duncan: 10,400 for the British alone). Batteries still fire most of their stock, but on troops
coming on, through the day.

Gate (art_husband_k 1 vs 0, local, same binary):
- 15 battles x 4 seeds: 14 bit-identical (only the british_line_1815 preset carries the doctrine); Waterloo 24
  seeds 77.5 -> 76.7 (-0.8, threshold 16): not WORSE.
- Waterloo checkpoints, 24 seeds (closeness): k_quiot_lhs 0.07 -> 0.66, dp_quiot_lhs 0.08 -> 0.53 (Quiot now
  reaches La Haye Sainte), hougoumont_held 0.71 -> 0.83, k_cav_squares 0.76 -> 0.88, dp_marcognet_ridge 0.53 ->
  0.64; worse: k_heavies 0.33 -> 0.08, k_counter_charge 0.46 -> 0.10, union_destroyed 0.68 -> 0.27,
  dp_donzelot_ridge 0.80 -> 0.46, loss_wellington 0.70 -> 0.50 (Wellington's losses fall: his guns spend their
  stock on the attacks instead of the French batteries and the waiting columns), dp_middleguard_attack 0.45 ->
  0.25. The Household/Union charge trigger is the Waterloo scenario's (owned elsewhere): it no longer fires when
  d'Erlon arrives in better order.
- inv: 15 x seeds 1-4, 60 runs, 0 violations.
- Audit seeds 1-2 (only Waterloo differs): holes 41.66 -> 40.65, idle_off 14.78 -> 14.78, face3 111.41 -> 114.24,
  melee_far 0.02 -> 0.07, overlap/rout_thru unchanged. Waterloo seeds 1-4: holes 15.49 -> 15.54, idle_off 2.57 ->
  1.67, face3 51.14 -> 51.63, edge 0.03 -> 0.02, melee_far 0 -> 0.05 (one run): within noise. Adopted (default 1).

## 5. Open

- Target distribution by sector (each battery on its own front) has no source read here beyond the order above.
- The French reserve park and resupply under fire (Sandham 1,100 rounds > his stock): no resupply for guns in the
  engine; batteries fire out and fall silent.

## 6. Resupply from the reserve (`art_resupply_k`, adopted)

Sources [V]: Sandham's brigade fired 1,100 rounds (Duncan II p. 438), more than its guns carried (116 a 9-pdr
with the brigade plus two reserve waggons of 84: II pp. 343-344); Mercer: "supplies of ammunition had been sent to
us during the action" (Journal I, 19 June) and the waggons were to be supplied "by my sending for it" to the depot
on the Brussels road (I p. 265); Bull's troop "short of ammunition" in the evening (Duncan II p. 435); Wood marched
on Paris with "over 20,000 rounds" for 123 pieces (II p. 436), so the reserve held at least one more full stock a
gun. French reserve park and the Grande Batterie's resupply (Aide-Memoire, Lachouque): searched, not found in a
readable copy; the French batteries get no supply (open).

Mechanism: a battery with a `supply` that has shot its stock out stays in place; the reserve waggons come up from
the park at the battery's own draught pace (unit `walk`) and are exchanged at the guns (handle_s, 60 s default
[D]); it then has one more full stock (loads 1). Guns never walk back to a supply point as missile foot do.
Data: the twelve Royal Artillery batteries at Waterloo, park at the Brussels road where the Nivelles road leaves
it at Mont-Saint-Jean (3910, 1400), the nearest point of the Brussels road behind the line on the map [U]; the
KGL, Hanoverian, Dutch-Belgian and Prussian batteries: no source read, none.

Gate (art_resupply_k 1 vs 0, the data in both arms; a battery with supply and k 0 behaves as before, silent
when shot out): 15 x 4 seeds, 14 battles bit-identical; Waterloo 24 seeds 76.7 -> 76.3 (threshold 16, not WORSE);
loss_wellington 0.50 -> 0.40, wellington_casualties 0.41 -> 0.33, dp_maitland_guard 0.71 -> 0.83. inv 0 on 15 x
seeds 1-4 (60 runs). Audit, Waterloo seeds 1-4 (the only battle that differs): holes 15.54 -> 12.09, idle_off 1.67
-> 1.14, face3 51.63 -> 45.41, melee_far 0.05 -> 0.02, edge 0.02 -> 0.03: better. Adopted.

## 7. The heavy-cavalry trigger (script entries 21-22): keyed on the sourced event; not re-keyed

The Union and Household orders fire on `enemy_near {command: union, gap: 250, kind: foot}`: d'Erlon's foot within
250 m of the Union Brigade's bodies (y 1770), i.e. the columns at the Wavre road and its hedge (y 2015-2040), which
is Siborne's moment (ch. X pp. 406-412 [V]: the heads of Alix's and Marcognet's brigades "crowned the crest ...
crossing the Wavre road and the straggling hedge" while Ponsonby waited at the hedge "to ensure the correct timing
of the charge"). That is the sourced event, so it is not re-keyed.

Why it fires less: in the sim d'Erlon's columns do not reach the road. Seed 1 (snapshots every 2 min): the
13e Leger & 17e, 19e & 51e, 21e & 46e and 25e & 45e columns come up the slope at ~1 m/s and stop with their centres
at y 2100-2125 (fronts ~2080-2100, 40-80 m short of the road), Firing and Charging against the three 1/95th Rifles
detachments posted at y 2060 in front of the road, then waver and rout there 13:50-14:08, ~300 m from the Union's
bodies. The trigger fired at 14:37 in the old run and at 19:29 with the guns now firing their stock on the
approaching columns (the guns' fire on "bodies of troops approaching" with "the most marked results": Duncan II
p. 453). The divergence is the columns' halt and break at the Rifles' screen 40-80 m short of the road, not the
trigger; the 95th's posting (three 100-man skirmish bodies spread along Kempt's whole front at y 2060, where Siborne
has them at the sandpit by La Haye Sainte and the knoll behind it) is the next thing to check.

## 8. The 1/95th re-posted per Siborne: parked (/tmp/claude-0/dpm/rs_95th_siborne.patch)

Siborne 1848 ch. IX pp. 331-332 and ch. X pp. 399-400 [V]: a knoll ~120 yards in front of the Wavre road before
Kempt's right, a large sand pit on its right adjoining the Charleroi road, a single hedge on the knoll's Allied side
~150 yards long from the Charleroi road; two companies (Leach) in the sand pit, one (Johnston) at the knoll hedge,
the rest lining the Wavre road from the crossroads. The patch moves the three 100-man bodies from Kempt's whole
front (x 4330-4790, y 2060) to the sand pit (two line2 bodies at 4025/4060, y 2125) and the knoll hedge (skirmish,
4075, 2097) and draws the hedge (y 2105, x 4000-4137).

Gate (data only, same binary): Waterloo 24 seeds 76.30 -> 76.25 (not WORSE); k_derlon_ridge 0.65 -> 0.84,
dp_quiot_lhs 0.53 -> 0.66, squares_hold_all 0.79 -> 0.94; dp_donzelot_ridge 0.46 -> 0.19, dp_marcognet_ridge
0.64 -> 0.32; k_heavies unchanged. inv 0 (Waterloo seeds 1-4). Audit, Waterloo seeds 1-4: holes 12.09 -> 12.55,
idle_off 1.14 -> 1.48, edge 0.03 -> 0.05 worse, face3 45.41 -> 45.07 better (seeds 1-2: holes 5.29 -> 5.93,
idle_off 0.47 -> 0.60): audit worse, so parked.

The heavies still do not fire at ~14:00: with the Rifles gone from in front of the road, seed 1's columns come on
to y 2088-2097 and stop against Bylandt's brigade, posted (Siborne p. 331 [V]: "upon the exterior slope ... deployed
in Front Line") at y 2085 in front of the road, which stays Steady and firing (13:44-13:50). In Siborne the brigade
gave way as the columns came on ("The retreat of Bylandt's Brigade having removed all impediment to the advance of
the central attacking Columns", p. 400; its flight, p. 396). The next divergence is Bylandt's brigade not breaking
(its state after Quatre Bras; the cohesion collapse at low loss, owned elsewhere), not the trigger.

## 9. Resupply for the other armies: sourced as none in the battle

| Army | Finding | Source | Mark |
|---|---|---|---|
| Hanoverian (Rettberg) | "had expended the whole of its ammunition, it withdrew to the rear as the Prussian Horse Battery, No. 7, came up, by which it was then relieved" | Siborne 1848 p. 542 | [V] |
| Prussian | the Park of Reserve Ammunition Waggons reached Wavre at 17:00 on the 17th and "the Corps and Batteries were furnished with a complete supply" (full stocks at the start, which the engine gives); no resupply on the field on the 18th found | Siborne p. 304 | [V]; on the 18th not found |
| French | the Grand Park "back of Charleroi" (positions of 15-16 June); the Guard battery at the end "had but one shot left for each gun ... gunners, with their ammunition spent, stood stoically beside their guns" | Houssaye, 1815 Waterloo (tr. 1900) p. 343 note; p. 234 | [V] |
| French, Grande Batterie's reserve | Aide-Memoire, Lachouque, Adkin's Waterloo Companion: archive.org lending-only (401); no readable source on its resupply on the 18th | -- | searched, not found |
| KGL, Dutch-Belgian | -- | searched, not found | not found |

So no supply is given to these batteries: the readable sources show batteries shot out and withdrawn or left
silent (Rettberg, the Guard battery) and parks well behind the field, not waggons coming up during the battle.
The Royal Artillery's resupply (section 6) is what the sources show; the asymmetry is the sources', recorded here.

### 8a. 95th re-post: audit extended to 8 seeds; landed

Waterloo seeds 1-8, both arms (per-seed difference new - base: mean, standard error): holes 25.94 -> 26.48 (+0.07,
se 0.20), idle_off 3.91 -> 3.17 (-0.09, se 0.11), face3 92.63 -> 87.05 (-0.70, se 1.12), edge 0.05 -> 0.05,
melee_far, overlap, rout_thru unchanged. The holes difference is a third of its standard error: noise. The re-post
is sourced and k_derlon_ridge (0.65 -> 0.84) and squares_hold_all (0.79 -> 0.94) improve, so it lands.

## 10. Bylandt's brigade: strength after Quatre Bras encoded; it still holds

**Input changed (data only).** The battalion strengths on the 18th are the Quatre Bras complement less the Quatre
Bras killed, wounded and missing, officers included. Source: De Bas & T'Serclaes de Wommersom, *La campagne de 1815
aux Pays-Bas* III, table p. 96, via the en.wikipedia Quatre Bras order of battle [S].

| Battalion | Before (unsourced) | 18 June | Derivation |
|---|---|---|---|
| 27th Jagers | 600 | 663 | 762 - 99 |
| 7th Line | 650 | 615 | 689 - 74 |
| 5th Militia | 500 | 400 | 476 - 76 |
| 7th Militia | 500 | 551 | 644 - 93 |
| 8th Militia | 600 | 467 | 524 - 57 |
| Brigade | 2,850 | 2,696 | |

Experience, quality and discipline (0.50 / 0.52 / 0.55) are left as they were. Sources read: Siborne pp. 331, 396 and
400 [V]; De Bas via Wikipedia [S]. Nothing found gives a number for the brigade's experience or fatigue on the 18th
beyond "the most battered and decimated unit among the Allies" (De Bas, Quatre Bras p. 541 [S]). Hofschröer and the
published Dutch archives were not reachable. Changing those values would be a tune, not a source. Position: Siborne
puts the brigade on the exterior slope (p. 331 [V]); De Bas has it moved behind the crest before the attack (Waterloo
p. 88 [S]). The scenario keeps Siborne's; the dispute is recorded, not settled.

**Gate.**
- Waterloo, 24 seeds: 76.25 -> 75.65 (-0.6; threshold +-16, not WORSE). No other scenario is touched.
- inv 0 on seeds 1-4.
- Audit, seeds 1-8, per-seed difference new - base (se): holes -0.01 (0.16), spread -0.06 (0.63), face3 +0.76
  (0.97), face_n +1.26 (1.73). All within noise.

**Result: the brigade still holds** (seeds 1 and 2, 12:20-13:30). The 7th Line falls from 615 to about 395-420
(roughly a third lost). The 5th Militia goes from 400 to about 345-370. Both stay Steady with morale 0.70-0.81, and
morale returns to the cap (0.81, 0.75) between bouts. The 27th Jagers and the 7th and 8th Militia lose nothing.

**Why: general mechanisms, traced on seed 1.**
1. **The columns are beaten before they arrive, and artillery does most of it.** French losses in the attack (t
   9000-10800 s, BSIM_DEBUG_CAS): about 1,720 to artillery, about 540 to small arms, and about 2 to melee. The
   13e Leger fought the 7th Line hand to hand for about 8 minutes with the melee bar at 0.00, so there was no shock.
   The Allied battery line in the scenario is evenly spaced at y 2020 and is unsourced. Siborne ch. IX pp. 351-352
   [V] gives the posts:
   - Rogers in front of Kempt;
   - Ross on the height behind La Haye Sainte at the crossroads;
   - Bijleveld half on the exterior slope above Papelotte and half behind Perponcher;
   - Rettberg on the knoll in front of Best;
   - Gardiner with Vivian on the extreme left;
   - Bull, Webber Smith, Whinyates, Mercer and Ramsay with the cavalry;
   - Beane, Sinclair and Braun in reserve near Mont St Jean.

   The sim instead puts Sandham, Krahmer, Webber Smith and Gardiner at x 4380-4850, square in front of d'Erlon's
   axis.
2. **The grand battery does not prepare the attack on Bylandt.** French guns choose the nearest or most threatening
   body. In seed 1 they fired at the 12th Light Dragoons (about 1,200 shots), Webber Smith (960), Ramsay (821) and the
   95th (532). The 7th Line took 428 shots and lost 72 men. Siborne pp. 392-393 [V] says the fire on Picton and
   Bylandt was "severely felt".
3. **Morale under a slow loss rate does not run down.** The drain scales with the loss rate over a 5-minute window
   (`m_loss_k x lr / m_loss_ref`). Recovery (`mor_relax`) closes the gap toward morale0 between bouts. A third lost
   over an hour (about 0.5%/min) drains less than recovery restores, so the line sits at its cap. In Siborne the
   brigade "evinced a considerable degree of unsteadiness" (p. 396) as the columns came on. That is the shock of a
   column's arrival, which point 1 prevents.

Next data fix proposed, not made: re-post the Allied batteries per Siborne pp. 351-352.

## 11. Allied batteries re-posted per Siborne pp. 351-352 (data only)

Before, the batteries stood in one evenly spaced row at y 2020-2060 that had no source. Four of them (Sandham,
Krahmer, Webber Smith, Gardiner) sat directly on d'Erlon's axis. Each battery is now placed as Siborne gives it
(*The Waterloo Campaign* 1848, ch. IX pp. 351-352 [V]); where a battery's opening post is described elsewhere,
the page is cited. Each entry carries a `posting_note`.

| Battery | Post | Source | Map position |
|---|---|---|---|
| Gardiner | extreme left, with Vivian | pp. 351-352 | (6425, 2040) |
| Bijleveld | split into its two halves of 4 guns: exterior slope above Papelotte; crest in rear of Perponcher's division | pp. 351-352 | (5700, 2150); (4500, 2030) [U spot] |
| Rettberg | highest point of the left wing, in front of the right of Best's brigade | p. 352 | (5400, 2040) |
| Rogers | in front of Kempt | p. 352 | (4700, 2030) |
| Ross | height behind La Haye Sainte by the crossroads | p. 352 | (4040, 2025) |
| Lloyd, Cleeves | with Alten | p. 352 | unchanged (3785, 3636) |
| Sandham | with Cooke, front line | p. 352 | (3250, 2025) [U spot] |
| Bolton | extreme right of the second line, overlooking the valley by Hougoumont | p. 378 | (2450, 1880) |
| Sympher | with Clinton, beside Bolton | pp. 352, 378 | (2650, 1890) |
| Webber Smith | with Clinton "but lower down the slope" | p. 378 | (2450, 2010) |
| Bull | main ridge in rear of the Great Orchard of Hougoumont | p. 377 | (3020, 2030) |
| Mercer | right of the second line (moved there from the hollow behind the centre) | Mercer, *Journal* I pp. 296-297 | (2150, 1820) |
| Whinyates | in reserve near Mont-Saint-Jean | p. 424 | (3980, 1470) |
| Braun | in reserve near Mont-Saint-Jean | p. 352 | (3820, 1470) |
| Ramsay | "with the Cavalry"; which brigade not found | p. 352 | (3125, 1580) [U] |
| Krahmer | with Chassé's division (Siborne puts the division at Braine l'Alleud, p. 350; this map has it behind the right) | Appendix order of battle | (2280, 1740) [U] |

Not re-posted, with no source found: Stevenart and Hawker. Siborne does not list a Stevenart battery at Waterloo, and
Hawker commanded the artillery of Colville's division, which was at Hal (Siborne's Appendix). The battery list
itself also differs from Siborne's: Kuhlmann, Petter, Heinemann, Moll, Beane and Sinclair are missing, and the guns
per battery do not match his counts (8 here, 6 in his list for most British batteries). That is an order-of-battle
question, left open.

**Gate.**
- Waterloo, 24 seeds: 75.65 -> 79.47 (+3.82; threshold +-16).
  - k_heavies 0.06 -> 0.76; union_destroyed 0.28 -> 0.94; k_counter_charge 0.08 -> 0.74.
  - dp_marcognet_ridge 0.19 -> 0.46; dp_donzelot_ridge 0.21 -> 0.38.
  - k_derlon_ridge 0.84 -> 0.53; dp_quiot_lhs 0.66 -> 0.43.
- inv 0 on seeds 1-4.
- Audit, seeds 1-8, per-seed difference new - base (se):
  - The facing error rates fall: face3_pct -5.30 (2.25), face_pct -4.81 (2.10).
  - holes +0.21 (0.19) and idle_off +0.11 (0.13) are noise; spread +1.34 (0.67) is about 2 se.
  - shape +1.81 (0.35) is a real rise. Every flagged body is a French cavalry regiment in `cav_column` whose
    width is more than 1.2x its depth. The flagged bodies are near full strength (mean 0.84-0.92 of their
    initial men in both arms). With the guns off d'Erlon's axis, the French horse is less worn when it moves in
    column. The rise is therefore more exposure of the `cav_column` geometry at full strength, which flags in
    both arms, not a new fault. Open: whether a full-strength column of squadrons should be wider than deep.

**Result.** With the guns off its axis, d'Erlon's attack reaches the line. The heavy-cavalry charge is then
triggered by the sourced event (k_heavies), and Milhaud's counter-charge follows.

## 12. The French grand battery moved to Siborne's intervening ridge (data only)

**Sources.**
- Siborne 1848 ch. X p. 384 [V]: ten batteries were "posted along a ridge that intervened between the French Right
  and the Allied Left Wing, affording the guns a range of from six hundred to eight hundred yards of the Duke's
  Line", the 12-pounders "drawn up with their Left close upon the Charleroi road"; 74 guns.
- Houssaye, *1815 Waterloo* (tr. 1900) pp. 189-190 [V]: "in front and to the right of La Belle Alliance a
  formidable battery of eighty guns": the 24 corps 12-pounders, the I Corps 8-pounders and three Guard batteries.
  The scenario's ten batteries (six 12-pdr, four 8-pdr, about 80 guns) follow Houssaye's composition.
- Adkin's *Waterloo Companion*: not readable (archive.org lending only).

**Placement.** The batteries now stand side by side from the Charleroi road eastward at the battery formation's
18 m a gun, about 1.4 km of front. Each sits on the highest ground of this map's DEM between 600 and 800 yards
south of the Allied line at y 2020 (y 2570-2750, x 4132-5437) [D]. Before, they were in a row at y 3340-3350,
about 1,300 m off, with two batteries west of the road. No timing is changed: the 11:50 bombard order stands.

**Gate.**
- Waterloo, 24 seeds: 79.47 -> 76.08 (-3.38; threshold +-16, not WORSE).
  - Improved: dp_marcognet_ridge 0.46 -> 0.66; dp_quiot_lhs 0.43 -> 0.59; k_derlon_ridge 0.53 -> 0.63;
    loss_wellington 0.60 -> 0.96; wellington_casualties 0.49 -> 0.81.
  - Worse: lhs_holds_midday 1.00 -> 0.41; k_heavies 0.76 -> 0.30; k_counter_charge 0.74 -> 0.24.
- inv 0 on seeds 1-4.
- Audit, seeds 1-8: the facing rates (face_pct +0.63, se 1.09; face3_pct +0.34, se 1.00), holes, spread and shape
  are all within noise.

**Why La Haye Sainte falls (seed 1).** The western 12-pdr batteries are now about 500 m from the farm. Choosing the
nearest target, they bombard the KGL garrison from 12:13: 134 artillery hits, against none before the change. In
Houssaye the French did not even use shells on the farm (p. 194). Napoleon's order named the troops at
Mont-Saint-Jean as the guns' target, not the nearest body. Section 13 encodes that.

## 13. The grand battery fires on the troops at Mont-Saint-Jean (`fire_on`, `art_objective_k`, adopted)

**Source: an order, not a doctrine.** Napoleon's order of 11:00 on the 18th, dictated to Soult:

> "the attack will commence by seizing the village of Mont-Saint-Jean, at the intersection of the roads. For this
> purpose, the batteries of the 2nd Corps and those of the 6th, will unite with those of the 1st. These twenty-four
> guns will fire on the troops at Mont-Saint-Jean, and Count d'Erlon will commence the attack"

(Houssaye, *1815 Waterloo*, tr. 1900, p. 185 [V].) Siborne pp. 392-393 [V] says the battery's fire on Picton's and
Bylandt's brigades was "severely felt".

I found no general French rule on choosing targets. The *Aide-Mémoire* and Adkin are not readable, and Adye and
Scharnhorst have nothing on it. So this is encoded as a field of the order (`fire_on` on a bombard order), not as a
doctrine flag like `guns_on_troops`, which came from Wellington's standing order to every battery.

**Mechanism** (`tactics.rs`; `Tuning::art_objective_k`, default 1).
- It applies to guns in Bombard mode whose order names `fire_on`.
- Among the bodies in range, in the fire arc and in sight, they pick the one with the least sum of (distance from
  the guns) + (distance from the objective): the body lying most nearly between the guns and the place the attack
  is to take.
- A cavalry body within 300 m is still met first.
- Without `fire_on`, nothing changes. Every other scenario is identical (4 seeds, old vs new binary; output
  byte-identical).
- Waterloo data: the 11:50 grand battery order gets `fire_on: [3900, 1400]`, Mont-Saint-Jean at the junction of the
  Nivelles and Brussels roads on this map.

**Gate.**
- Waterloo, 24 seeds: 76.08 -> 79.12 (+3.03).
  - lhs_holds_midday 0.41 -> 1.00; k_cav_squares 0.42 -> 0.72; k_counter_charge 0.24 -> 0.46; picton_killed
    0.35 -> 0.51; fr_captured 0.31 -> 0.49.
  - Worse: dp_household_charge 0.25 -> 0.18; dp_marcognet_ridge 0.66 -> 0.60.
- Other battles: identical. inv 0 on seeds 1-4. Unit tests pass.
- Audit, seeds 1-8: holes -0.60 (se 0.36), face_pct -1.05 (0.93), spread +0.61 (0.34). All within noise.

Seed 1, artillery hits on Allied bodies 11:50-14:00: the 27th Jagers 152 -> 234, the 7th Line 141 -> 227, the
5th Militia newly in the top twelve, and Picton's battalions still the most hit. La Haye Sainte's garrison takes no
artillery hits (115 before).

## 14. The grand battery's opening re-timed (data only)

**What the sources say.**
- Houssaye, *1815 Waterloo* (tr. 1900) pp. 189-190, 193 [V]:
  - The 24 corps 12-pounders "at the outset of the action ... had been judged sufficient to cannonade the enemy's
    centre". Napoleon then reinforced them with the I Corps 8-pounders and three Guard batteries.
  - The battery of eighty pieces began firing at "about half-past one". After half an hour's cannonade, d'Erlon
    advanced.
- Siborne 1848 pp. 391-392 [V]:
  - The order for the attack went out at "about half past one, or perhaps a quarter before two o'clock".
  - The 74 guns discharged over the heads of the columns "as the masses began to descend the exterior slope".
  - The cannonade before that "had from the commencement been principally directed against" the Allied right wing.
- **The disagreement:** both put the whole battery's opening at about 13:30. Houssaye has it half an hour before the
  advance; Siborne has it with the advance.
- The scenario's 11:50 (Lord Hill via en.wikipedia [S]) is kept for the corps 12-pounders' opening.

**Data changes.**
- The Grand Battery command is split, insert-only, into three:
  - `gb_corps12`: the three western 12-pdr batteries, with their left on the road (Siborne p. 384). These are the
    "twenty-four guns" of Napoleon's order. They keep the 11:50 bombard, with `fire_on` Mont-Saint-Jean.
  - `gb_guard12`: the three Guard 12-pdr batteries.
  - `grandbattery`: the four I Corps 8-pdr batteries.
- `gb_guard12` and `grandbattery` open at 13:30 (Houssaye's time).
- d'Erlon's attack order stays at 13:00. Both sources put it later (Siborne about 13:30-13:45, Houssaye about 14:00).
  That is a separate data question.

**Gate.**
- Waterloo, 24 seeds: 79.12 -> 81.07 (+1.95).
  - Improved: k_heavies 0.30 -> 0.79; k_quiot_lhs 0.40 -> 0.81; dp_kempt_hedge 0.34 -> 0.83; dp_household_charge
    0.22 -> 0.58.
  - Worse: squares_hold_all 0.81 -> 0.62; dp_donzelot_ridge 0.66 -> 0.27; k_cav_squares 0.76 -> 0.44.
- inv 0 on seeds 1-4.
- Audit, seeds 1-8: within noise. holes +0.55 (se 0.31), face_pct +1.31 (1.33), shape -0.49 (0.48).

**Bylandt now gives way as the columns come on.** On seeds 1-4 the first column comes within about 165 m of the
brigade at about 13:40. The battalions turn Shaken from 13:55-14:05, and some rout between 14:05 and 15:10. Before
this change they broke at 12:10-12:35 under the bombardment alone.

## 15. The close column of squadrons drawn with its distances (`sq_gap_k`, adopted)

**The drill book.**
- **French:** *Ordonnance sur l'exercice et les évolutions de la cavalerie* of 6 December 1829 (archive.org
  bub_gb_5ipItRQhZwgC, bub_gb_lr-4b7uvn_MC) [V]:
  - Squadron complement: 48 files (Évolutions de régiment art. 776-777), in two ranks.
  - The rear rank stands one pace (1 m) from the front rank, head to croup (École du cavalier).
  - In close column each squadron halts "à 12 pas (12 mètres) de l'escadron qui précède" (art. 811-818).
  - This 1829 text replaced the provisional ordonnance of 1804, which was in force in 1815 and whose text was not
    found. Nafziger and Elting were not readable: Elting is archive.org lending-only, and no Nafziger summary was
    found.
- **British:** *Instructions and Regulations for the Formations and Movements of the Cavalry*, 1799, S. 54 [V].
  - Close column: "one horse's length between squadrons".
  - A file takes about 34 inches (0.86 m).
  - Close order between ranks is half a horse's length, "about three and a half feet".
- **Squadrons per regiment:**
  - Waterloo: 3. Milhaud's 24 squadrons were in 8 regiments (Siborne p. 443 [V]).
  - Austerlitz: about 3.5 on average (napoleonistyka summary [S]).

**Engine.** The common `cav_column` was file_w 1 m, rank_d 3 m, 8 ranks (four squadrons of two ranks) drawn as one
solid block: a 350-man regiment was 44 m wide by 24 m deep. Frontage and rank depth agree with the drill books
(about 1 m a file; a horse's length plus the 1 m between ranks is about 3 m a rank). What was missing is the 12 m
between squadrons. So the formation was wrong, not the audit.
- A close column of 3 or more squadrons of at most 48 files is no more than about 1.2 times as wide as it is deep
  (48 m by 3 x 6 + 2 x 12 = 42 m). The audit's shape threshold (width > 1.2 x depth) agrees with the drill book.
  The audit is left as it is.

**Fix.**
- New FormationDef fields `sub_ranks` and `sub_gap`: depth = ranks x rank_d + (sub-units - 1) x sub_gap. This is
  applied in `recompute_dims` and where a body loses rear ranks (morale.rs).
- Tuning `sq_gap_k` (default 1) switches it.
- The Napoleonic library overrides `cav_column` with `sub_ranks` 2 and `sub_gap` 12 m (the French figure). The
  common formation used by the other eras is unchanged. One `cav_column` serves both armies; the British
  1799 close column would be shallower, and that is recorded as open.
- A 350-man regiment is now 44 m wide by 60 m deep (was 24 m deep).

**Gate.**
- 15 battles x 24 seeds: sum -0.3 (threshold +-16).
  - Austerlitz 77.2 -> 77.0; Waterloo 81.1 -> 80.9; the rest identical.
- inv 0 on 15 battles x seeds 1-4.
- Audit, seeds 1-8:
  - Waterloo: shape 5.66 -> 0.00. idle_off +0.24 (se 0.13) and the face rates (+0.5-0.9, se 1.0) are within noise.
  - Austerlitz: shape 3.39 -> 0.01; face_pct -1.28 (se 0.33); idle_off -0.30 (0.13).
  - Cowpens: identical.

## 16. d'Erlon's advance re-timed to 13:45 (data only)

**Sources.**
- Siborne 1848 pp. 391-392 [V]: the order for the Grand Attack was sent "about half past one, or perhaps a quarter
  before two o'clock", and the columns advanced as the 74 guns opened over their heads.
- Houssaye p. 193 [V]: the order went to Ney at "about half-past one"; the battery fired for half an hour, then
  d'Erlon's infantry passed through it, about 14:00.
- Wikipedia [S], the source of the scenario's 13:00 and of the grading checkpoints dp_*_ridge at 13:55: "a little
  after 13:00 ... advancing at about 13:30".
- 13:45 is Siborne's later time and the earlier side of Houssaye's. The disagreement is recorded in the scenario's
  `timing_note`.

**Data changes.**
- The four divisions' attack orders and Jacquinot's cover of the right: 13:00 -> 13:45.
- Wathier's supporting advance keeps its 45 minutes after the attack: 13:45 -> 14:30 [U].

**Gate.**
- Waterloo, 24 seeds: 80.92 -> 77.12 (-3.80; threshold +-16, not WORSE).
- inv 0 on seeds 1-4.
- Audit, seeds 1-8: spread -1.49 (se 0.33) and idle_off -0.27 (0.14) improve; the rest is within noise.

**Where the points went.** Almost all of the loss is in timing-keyed checks that rest on Wikipedia's earlier timeline:
- dp_donzelot_ridge, dp_marcognet_ridge and dp_quiot_lhs (sampled at 13:55): about 0.35-0.52 -> 0.06.
- derlon_repulsed (window 13:15-14:45): 1.00 -> 0.70. The median repulse is now about 15:00, was 14:04.
- k_counter_charge 0.73 -> 0.14; dp_household_charge 0.50 -> 0.28.
- Better: k_cav_squares 0.58 -> 0.80.

These checks conflict with Siborne and Houssaye: a column cannot be at the Allied hedge ten minutes after setting
out 1,300 m away. Reconciling the grading windows with the [V] sources is open for the grading owner; nothing in the
grading was changed here.

**Knock-on effects (seeds 1-4).**
- Columns reach Bylandt at about 14:25. The brigade turns Shaken or Wavering at 13:55-14:10 under the full
  battery's fire (opened 13:30, Houssaye's half hour) and breaks as the columns arrive.
- The Union Brigade crosses the Ohain road at 14:25-14:40 (was about 13:45). union_destroyed median about 15:00-15:35.
- Ney's first cavalry contact is unchanged at about 16:00.

## 17. squares_hold_all and dp_donzelot_ridge after the re-times; roundshot through a hollow square (`hollow_sq_k`, adopted)

**Re-measured on d316142** (24 seeds): squares_hold_all 0.58, dp_donzelot_ridge 0.06.

**dp_donzelot_ridge.** This check samples Donzelot's column at the hedge at 13:55, from Wikipedia's "advancing at
about 13:30". It fell twice:
- 0.66 -> 0.27 with the battery re-time (section 14). Until 13:30 the 8-pdrs stood limbered on the ridge across the
  columns' path at y 2600-2750, so the 13:00 advance had to pass through them.
- 0.37 -> 0.06 with d'Erlon's sourced 13:45 start (section 16). The columns now reach the line at about 14:25.

A column that sets out 1,300 m away at 13:45 cannot be at the hedge at 13:55. This is the grading conflict recorded in
section 16, not a mechanism to fix. It is left for the grading owner.

**squares_hold_all.**
- In seeds 1-6 the squares that broke before French horse were Pack's 42nd and 44th, Best's or Clinton's landwehr,
  and others, at 15:10-15:50.
- They broke at low steadiness: s 0.29-0.44, p_break 0.20-0.37 (BSIM_DEBUG_CHARGE).
- They had been bled by roundshot. Seed 4: the 42nd lost about 310 of 500 and the 44th about 233 of 400 to
  artillery, most of it from I Corps 8-pdr battery 2 at about 800 m. The 44th lost 145 men in square to 368 shots.
- With the 8-pdrs opening at 13:30 their stock lasts into the cavalry hour, when the battalions stand in square.

**The engine error.** Roundshot counted the men in the ball's path as path x (men / area) x lane. For a hollow square
that spreads its four faces' men over the hollow. A ball crosses only the two faces in its path, n ranks each:
2n x lane / file_w.
- The square is drawn hollow already (world.rs: side L = men x file_w / 4n + n x rank_d). For the 4-deep square the
  old count is about double.
- Fix: `hollow_sq_k` (default 1) takes the smaller of the two counts for all-round formations. It is derived from the
  geometry, with no constant. Siborne p. 445 [V] describes the 4-deep squares.

**Gate.**
- 15 battles x 24 seeds: sum +0.5. Waterloo 77.1 -> 77.5, Austerlitz +0.1, the rest identical.
- squares_hold_all 0.58 -> 0.81 (back to its level before the re-time). k_cav_squares 0.80 -> 0.78; squares_hold
  0.98 = 0.98.
- inv 0 on 15 battles x seeds 1-4.
- Audit, seeds 1-8: Waterloo, Austerlitz and Cowpens all within noise (largest: Waterloo idle_off -0.14, se 0.10).

**The British close column (item 3).** Not done. No British cavalry body uses `cav_column` in any scenario (only the
French at Waterloo and the French, Austrian and Russian horse at Austerlitz), so a British override would change
nothing that can be measured. The library has no per-army formation override: formations are keyed by id, so a
British column would be a new id, e.g. `cav_column_br` in br_heavy_cav's list. Recorded as open.

## 18. d'Erlon's columns start from the inner brow of the intervening ridge (data only)

**Weighing the sources.**
- Siborne 1848 [V]:
  - p. 385: "the Infantry Columns had advanced to the inner brow of the intervening ridge, when Ney sent word ...
    that the preliminary arrangements were completed".
  - pp. 391-392: "As the heads of the Columns cleared their own line of Batteries ranged along the crest of the
    intervening ridge ... as the masses began to descend the exterior slope".
- Houssaye pp. 190, 193 [V]:
  - "close on one o'clock ... all was ready".
  - "the main battery suspended its fire for a minute, to allow of the passage of d'Erlon's infantry".
- Both have the columns starting just behind the battery line and passing through it. Houssaye gives no
  1,300-1,400 m figure: that is Wikipedia's figure for the corps' morning position, which dp_derlon_deployed keeps
  at 11:00. The disagreement is only in time (13:30-13:45 vs about 14:00, section 16), not in place.
- Hamilton-Williams and Barbero are archive.org lending only and were not read.

**Data change.** Insert-only script orders at 12:45 [U] move Quiot's, Donzelot's, Marcognet's and Durutte's
divisions north, keeping their arrangement (`deploy: keep`), to about 100-150 m behind the battery crest (y
2830-2900). The attack orders at 13:45 are unchanged.

**Gate.**
- Waterloo, 24 seeds: 78.07 -> 79.63 (+1.57; threshold +-16).
  - Improved: k_derlon_ridge 0.85 -> 0.99; k_heavies 0.78 -> 0.96; dp_marcognet_ridge 0.06 -> 0.42;
    dp_donzelot_ridge 0.06 -> 0.17; k_quiot_lhs 0.17 -> 0.35.
  - Worse: squares_hold_all 0.81 -> 0.69; hougoumont_held 0.75 -> 0.66.
- inv 0 on seeds 1-4.
- Audit, seeds 1-8:
  - holes -0.44 (se 0.23) and face_pct -1.45 (0.96) are within noise or better.
  - idle_off +0.30 (se 0.10) is a real rise. Seeds 4 and 6 show where it comes from: a few bodies standing turned
    away for many snapshots. These are a La Haye Sainte KGL company (43 snapshots), the Blues (51), the 3e
    Cuirassiers (36) and the Guard chasseurs (33), each after the cavalry fight now that the heavies charge more
    often. None of d'Erlon's moved divisions appears. The rise is knock-on exposure, not the move itself; it is
    recorded open.

## 19. Adversarial review: the grand battery's source settled on merit; the corps 12-pdrs open at 13:30 (data only)

The review (hillclimb_review.md top 10 no. 7) asked whether 6996cae chose Houssaye over Siborne because it scored
higher. On re-reading both, they **do not disagree on the opening**:
- Houssaye bk III ch. III.iii [V]: "It was nearly half-past one. The Emperor sent to Ney the order to attack. The
  battery of eighty guns opened ... After a half-hour's cannonade the great battery suspended for an instant its fire,
  in order to permit the infantry of d'Erlon to pass." The line 6996cae quoted for an early opening ("the twenty-four
  12-pounders which at first had been thought sufficient", ch. III.ii) describes the 11:00 plan, not a firing time.
- Siborne 1848 pp. 391-392 [V]: the 74 guns discharge over the columns' heads as they descend (13:30-13:45); before
  that the cannonade "had from the commencement been principally directed against" the Allied right wing.
- Uxbridge, an eyewitness, saw the advance "supported, too, by a tremendous discharge of Artillery from all parts of
  their line ... at about 1.30 p.m." (Waterloo Letters 1891 No. 5 p. 8 [V]).
- The 11:50 kept for the corps 12-pdrs is Lord Hill's stop-watch time for the battle's first gun (Fitchett via
  en.wikipedia [S]). Houssaye (ch. III.i) gives that first gun as a II Corps divisional battery firing on Hougoumont at
  11:35. Wikipedia attaches Hill's time to the grand battery and adds that other sources put the opening between noon
  and 13:30 (Barbero p. 131). No source read has the 12-pdrs on the centre from 11:50.

**On merit:** both authors agree on ~13:30 for all the guns; the only difference is whether a half-hour cannonade
preceded the advance (Houssaye, French side, written from Reille's and the French reports) or came with it
(Siborne, who had the letters of the British officers under the fire; Uxbridge's letter supports him). The scenario's
d'Erlon order at 13:45 sits between them. So `gb_corps12` now opens at 13:30 with the rest.

**Both runs, 24 seeds, reported regardless** (same seeds; graded on main's current grading, grading/waterloo.md 10):

| Battery timing | Fidelity | Notable |
|---|---|---|
| 6996cae: corps 12-pdrs 11:50, rest 13:30 | 81.09 | squares_hold_all 0.69, dp_maitland_guard 0.82 |
| all three parts 13:30 (both sources) | 81.31 | squares_hold_all 0.81, dp_maitland_guard 0.66, union_destroyed 1.00 -> 0.93 |

On the old (69d4d7a) grading: 79.65 -> 79.77. inv 0 on seeds 1-4. The change is within seed noise; it is adopted because it is what the
sources say, not for the score. lhs_holds_midday is 0.96 in both.

## 20. Adversarial review of `art_objective_k` (115d126): the gain came from the unsourced 11:50 opening

Claim tested: Napoleon's order ("these twenty-four guns will fire on the troops at Mont-Saint-Jean") made
lhs_holds_midday go 0.41 -> 1.00. Test: vary the objective's weight (local build where the term is
`art_objective_k x distance to the objective`; k = 1 is bit-identical to main), and move `fire_on` to the Allied
crest on the Charleroi road (3990, 2000), on main after section 19 (all the battery opening at 13:30).

| Variant (16 seeds) | Fidelity | lhs_holds_midday | squares_hold_all |
|---|---|---|---|
| k 0 (nearest body, no order) | 80.36 | 0.94 | 0.62 |
| k 0.25 | 81.57 | 1.00 | 0.75 |
| k 1 (main) | 81.17 | 1.00 | 0.84 |
| k 4 | 79.05 | 0.94 | 0.84 |
| k 1, fire_on at the Allied crest | 82.08 | 1.00 | 0.72 |

Grand-battery rounds on La Haye Sainte's garrison, seed 1 (rounds on the garrison / all rounds; garrison
casualties), from `BSIM_DEBUG_FIRE` with the time added:

| Variant | 13:00-14:00 | 14:00-15:00 | 15:00-16:00 | garrison cas by 16:00 |
|---|---|---|---|---|
| corps 12-pdrs at 11:50 (before section 19), k 1 | 412/2229 | 212/3083 | 557/1505 (to 15:30) | 363 by 15:30 (57 by 14:00) |
| same, k 0 | 515/2329 | 19/3810 | 305/1794 (to 15:30) | 264 by 15:30 (140 by 14:00, 98 of them 12:00-13:00) |
| 13:30 opening, k 0 | 296/2116 | 131/5238 | 27/2349 | 120 |
| 13:30 opening, k 0.25 | 263/2103 | 58/4927 | 130/2647 | 142 |
| 13:30 opening, k 1 | 43/1968 | 20/5016 | 232/2805 | 145 |
| 13:30 opening, k 4 | 0/1457 | 294/4795 | 94/2392 | 112 |
| 13:30 opening, crest | 45/1967 | 53/4639 | 250/2707 | 132 |

**Verdict: compensating, not causal.** The 0.41 -> 1.00 was the order diverting the corps 12-pdrs' fire from the farm
in the 12:00-13:30 hours they were (wrongly) in action: with k 0 they put 39% of their 12:00-13:00 rounds and ~100
casualties on the garrison before 13:00 (140 by 14:00, against 57 with k 1). The order did not spare the farm over
the day (seed 1: 363 garrison casualties by 15:30 with k 1, 264 with k 0); it moved the fire later, past the hour
the routs check is most sensitive to. With the opening at its sourced 13:30, the garrison holds at every weight and with
the objective moved; the garrison's artillery casualties by 16:00 (112-145 on seed 1) do not depend on k. No source
read describes the battery firing on the farm (Siborne pp. 404-406 has Baring's losses to skirmishers and the
columns), so the ~120-145 garrison casualties from guns are themselves a divergence to trace (target choice on a
walled post [open]). The fidelity spread (79.1-82.1) is within 16-seed noise except k 4. Recommendation: keep the
order as data; A/B `art_objective_k` 0 against 1 at 24 seeds once the guard window passes, and fold it into one
target-priority function with the no-counter-battery filter (hillclimb_review consolidation 4a). The weight change
is in the parked patch /tmp/claude-0/dpm/hv_art_full_roundtrip.patch (it removes lines added within 3 days).

## 21. Adversarial review of `art_husband_k` (81a2735): the ammunition economy is a property of every gun

The trace: on main, the French grand battery opens at 13:30 and is silent from about 16:00, shot out, all three
parts (seed 1, rounds per hour: 8-pdrs 724 / 2362 / 1502 / 0 / 51 from 13:00 to 17:00; Guard 12-pdrs 800 / 1232 / 647
/ 0). Houssaye has the Guard battery still in action at the end with "but one shot left for each gun" (p. 234,
section 9), so the stock lasted the afternoon. The cap that would make it last, rounds left / daylight left beyond
effective range, was applied only under the British guns_on_troops order.

Split (parked patch, see below): `ammo_econ_k` (new, 0 until gated) applies the rate cap to every gun whatever its
orders; guns_on_troops then keeps only the narrow "not to engage with artillery" target filter. The second
definition of effective range is merged: `WeaponDef::effective_range()` (the weapon's `eff_range` where given, else
the range at which its p_hit table halves) replaces `World::half_hit_range()` and serves eff_range_k too.
Bit-identical at defaults (micro tests, Hastings and Waterloo seed 1 byte-identical).

| 24 seeds | ammo_econ_k 0 (main) | 1 (all guns) |
|---|---|---|
| Waterloo | 81.31 | 81.29 (squares_hold_all 0.81 -> 0.62, derlon_repulsed 0.77 -> 0.85) |
| Austerlitz | 77.15 | 76.86 |
| Cowpens | 69.90 | 69.09 |

With it on, the French battery fires on into 16:00-18:00 (seed 1: 8-pdrs 358 / 145 rounds in 16:00-18:00, Guard
12-pdrs 199 / 35) as the sources have it. Not adopted: the economy is sourced for the British only (Frazer to
Mercer "to economise our ammunition", Duncan II p. 461); its extension to every army is the claim under test [U],
and the daylight-left horizon is wrong for a one-hour battle (Cowpens' 3-pdrs are held to 50 rounds over the
rest of the day). Constants: HUSBAND_CLOSING_MS 0.3 m/s and HUSBAND_MIN_MIN 30 min remain [U] (no source found; the
slowest sourced drill step is 0.76 m/s, Steuben's common step, drill_paces.md 1d). Open: a horizon from the
expected length of the action, not daylight; a source for French and Austrian/Russian practice.

## 22. Adversarial review of `art_resupply_k` (f36da37): one refill path, a round trip, and a battery that never ran dry

Findings:
- Third copy of the refill code: art_resupply_k's block and the `resupply` block in combat.rs both counted
  `refill_s`, so a gun within 25 m of its park advanced the timer twice a tick with both switches on. Consolidated
  into `World::refill_wait()` (tactics.rs): one path that says how long a shot-out body waits (foot at the carts,
  handle_s; guns where they stand, waggon trip + handle_s); combat.rs takes the load in one place.
- `resupply_due`'s early return for guns was not gated by the switch; now it is (art_resupply_k 0 gives the
  pre-f36da37 behaviour: guns go back to the park as foot do).
- **The switch was almost inert:** "shot out" meant every weapon empty, case included, so a battery that had spent
  its roundshot but kept its case (never fired beyond ~300 m) never sent for the reserve and stayed silent at range.
  The new rule counts a battery as shot out when its roundshot and shell are spent.
- The trip was one-way at draught pace; Mercer sent his waggons back to the depot to be refilled (Journal I p. 265):
  now two legs (ART_SUPPLY_LEGS 2).
- British-only park: sourced as the sources' asymmetry (section 9), not a modelling choice.

Micro test scenarios/tests/battery_resupply.json (a 9-pdr battery with 12 rounds a gun, two loads at a park 400 m
back, a column at 700 m), seed 1: with the old rule the battery never counts as shot out (column loss 18.2%, the
same with art_resupply_k 0 and 1); with the new rule it fires 0-9 min, waits 14 min (2 x 400 / 0.95 + 60 s = 15.0),
fires 24-29 min, and the column loses 33.5%. Bit identity of the consolidation alone (one-way, old "shot out"):
the four resupply micro tests and the new one, with art_resupply_k 1 and 0, and Hastings and Waterloo seed 1,
byte-identical to main apart from wall time.

Waterloo 24 seeds, round trip + roundshot-spent rule: 81.31 -> 81.14 (noise). Not landed: every line it replaces was
added within the last 3 days and the landing helper's revert guard refuses it (LAND_ALLOW_REMOVE not used, by
instruction). Parked:
- /tmp/claude-0/dpm/hv_art_consolidate_bitid.patch: the consolidation, the effective-range merge, ammo_econ_k (0) and
  the objective weight; bit-identical to main.
- /tmp/claude-0/dpm/hv_art_full_roundtrip.patch: the same plus the round trip, the roundshot-spent rule and the micro
  test (behaviour change on Waterloo only, the one scenario with gun supply). Needs inv 0 on Waterloo 1-4 before
  landing.
