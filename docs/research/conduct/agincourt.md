# Conduct research: Battle of Agincourt (25 October 1415)

Purpose: per-contingent conduct inputs, archery volumes, and per-phase validation checkpoints for the battle simulator. Complements `docs/research/battles/agincourt_austerlitz.md` (strengths, timeline, casualty bands) by adding unit-level detail, the archery model, and schema mapping.

Confidence tags: [H] high, [M] medium, [L] low or contested, [X] inference or assumption made for the sim (not in a source).

Source access note: National Archives pages (campaign and battle, account page 1, blog) returned 403 or were not fetched; the Osprey blog returned 503; the Wikipedia article was read in full. Primary chronicles (Gesta Henrici Quinti, Le Fèvre, Monstrelet, Wavrin, Gilles le Bouvier) were read only through secondary summaries. Keegan, Curry, Barker, Sumption, Rogers, Mortimer, Strickland & Hardy, Livingston were not read directly; page references below are as cited by the Wikipedia article or by secondary summaries. Check every page reference against the book before use as a validation input.

---

## 1. Sources and what each supports

| Source | Date | Conduct content | Reliability |
|---|---|---|---|
| *Gesta Henrici Quinti* | c. 1417–22 | English array with stakes "before the archers"; French mounted companies to break the archers; the prisoner order (trigger: rearguard regroup) | English, pro-Henry, written near the baggage. Overstates French numbers. |
| Jean Le Fèvre de Saint-Rémy | c. 1420s | ~900 English men-at-arms; French rearguard "marching forward in battle order" (prisoner trigger) | French herald, close to events; pro-French. |
| Enguerrand de Monstrelet | 1440s | 600 English dead | Secondhand, Burgundian. |
| Jean de Wavrin | 1470s | 1,600 English dead; "six to one" claim (not usable) | Late. |
| Walsingham, Monk of St Denis, Berry herald | mixed | 3,069 knights/squires killed (Walsingham); 10,000 men-at-arms (Berry) | Partisan, inflated. |
| Curry, *Agincourt* (2000; 2006) | modern | English 9,000; French 12,000; ~6,000 French killed; archers "could scarcely lift" weapons (p.159); prisoner trigger (pp.37, 163); heralds 3,069 (p.53) | Standard. Cited via WP. |
| Barker, *Agincourt* (2005; 2015 ed.) | modern | English 6,000; 112 English dead identified (p.324); prisoners 700–2,200 (pp.337–368); mud and armour (p.301); horses trampling (p.297); killing of prisoners (pp.305–308); three-hour standoff (p.290) | Standard. Cited via WP. |
| Sumption, *Divided Houses* (2015) | modern | English ~6,000; French ~14,000; field 750 yd (WP citing p.454) | Cited via WP. |
| Keegan, *The Face of Battle* (1976) | modern | Stakes (pp.90–91; Henry moved the stakes); cavalry failure and horses (pp.92–96); prisoner killing intent and ~200 archers (pp.107–112) | Cited via WP and a secondary summary. Keegan also argued the stakes were a chequerboard, not a barrier (history.org.uk summary) [M]. |
| Mortimer, *Fire and Sword* (2009) | modern | English 8,000–9,000 (pp.565–566); French 14–15,000; 260-mile march in ~2.5 weeks (pp.436–437); archers at ~300 yd (pp.436–439) | Cited via WP. |
| Rogers (2008) | modern | Field, French 14–15k up to 24–25k with servants (pp.57–62); longbow limits against breastplates (summary) | Cited via WP and a secondary summary. |
| Strickland & Hardy, *The Great Warbow* (2005) | modern | Sustained rate "six a minute" for heavy bows (p.31); draw weights; penetration at 240 yd (pp.272–278) | Cited via the acoup blog and the Wikipedia longbow article. Not fetched. |
| Livingston, *Agincourt: Battle of the Scarred King* (2023) | modern | 800 flank horsemen; simulation: "well over half the riders wouldn't have made it" to the English lines (p.253) | Cited via acoup blog. Not fetched. |
| Soar et al. (2010) | experimental | ~7 s to draw, aim and loose a heavy war arrow at a moving target | Cited via the Wikipedia longbow article. |
| Country Life (popular) | — | "8 volleys in the first minute", "nearly 50,000 shafts" | Popular; use only as an upper-bound sanity check. |

Repo references: `docs/research/battles/agincourt_austerlitz.md` Part A; `crates/sim/data/medieval.json` (longbow: `rof` 8, `ammo` 72, `range` 280; `english_longbowman`); `crates/sim/src/scenario.rs`.

---

## 2. Order of battle and contingents

### 2.1 English (Henry V), total about 6,000–9,000

Sources:
- Gesta: ~900 men-at-arms and ~5,000 archers (~6,000) [M]. Barker, Sumption, Rogers: ~6,000 [M].
- Curry: ~9,000 [M]. Mortimer: 8,000–9,000 [M]. Wikipedia text (citing Mortimer): about 1,500 men-at-arms and 7,000 longbowmen [M].
- **Sim default:** 6,000 (Gesta-consistent) with a sweep to 9,000. The archer:man-at-arms ratio is about 5:1 in all sources (Mortimer p.566: "about 5/6 archers") [M].

Contingents (three divisions of men-at-arms with archers at the flanks):

| Contingent | Leader | Strength [conf.] | Equipment | Armour | Formation | Notes |
|---|---|---|---|---|---|---|
| Right division (men-at-arms) | Edward, Duke of York | ~300–500 men-at-arms [X] | Dismounted; poleaxe, sword, dagger, mallet/hatchet [L] | Plate or mail with bascinet [M] | Dismounted, 4 deep [M] | York's death in the battle is widely reported; not verified in this pass [L]. |
| Centre division (men-at-arms) | Henry V (personally) | ~500 men-at-arms [X] | As above | As above | Dismounted, 4 deep [M] | Henry fought in the melee and was struck on the helmet [M]. |
| Left division (men-at-arms) | Thomas, Lord Camoys | ~300–500 men-at-arms [X] | As above | As above | Dismounted, 4 deep [M] | Left placement per Wikipedia; Wikipedia's summary also mentions a version with Henry centre and York right (a disagreement, see §9). |
| Archers (on the flanks, forward) | Thomas Erpingham (archers' commander) | ~5,000–7,000 longbowmen [M] | Longbow, arrows in sheaves, bracer; light padded or no armour [M] | Minimal | Wings pushed forward; angled stakes ("palings") in front; some sources describe wedge or V shapes [L] | Woods on both flanks. |
| Stakes | — | Not a unit | Sharpened wooden stakes about 1.5–1.8 m, iron-bound, angled [M, Gesta] | — | In front of archers | Re-positioned by Henry at dawn (Keegan pp.90–91; Wikipedia) [M]. |

### 2.2 French (Constable Charles d'Albret; Dukes of Bourbon, Alençon; Marshal Boucicaut), total about 12,000–15,000

Sources: Curry 12,000 [M]; Sumption 14,000 [M]; Mortimer and Rogers 14,000–15,000 [M]; Berry 10,000 men-at-arms; Rogers up to 24,000 with armed servants [L]. **Sim default: 14,000 fighting men, with 6,000–8,000 armed servants as a separate rear group (X).**

Deployment (Wikipedia, citing Curry 2000 pp.181, 60–61 and Barker pp.281–282):

| Contingent | Strength [conf.] | Formation | Leader(s) | Notes |
|---|---|---|---|---|
| Vanguard "battle" | ~4,800 men-at-arms [M] | Dismounted, ~16 ranks deep (Curry 2000 p.181, via WP) [L on depth] | Dukes of Bourbon, Alençon, others [L] | About one bowshot ahead of the main battle [M]. |
| Main battle | ~3,000 men-at-arms [M] | Dismounted, deep, behind the vanguard | d'Albret / Marshal Boucicaut [L] | — |
| Mounted flank wings | 800–1,200 (Wikipedia; mounted elite) [M]; existing repo doc said ~600 per wing [L] | Mounted, on the vanguard's flanks | Clignet de Brébant and Louis de Bosredon [M] | The charge force. Woods limited flanking; the stakes blocked frontal approach. |
| Rear (mounted) | ~200 mounted men-at-arms [M] | Mounted, to attack the English rear | — | Not used in the charge; "leaderless", a dumping ground for surplus troops (Barker pp.281–282) [M]. |
| Missile troops | 4,000–5,000 crossbowmen and some archers (existing repo doc; Curry/Rogers/Mortimer per that doc) [L] | Behind the vanguard | — | Not confirmed in this pass; check before use. |
| Armed servants (gros valets) | 6,000–12,000 (if counted) [L] | Rear, separate; "rearguard" in Barker's view (Barker pp.278–279) | — | The prisoner trigger (§4.9) is linked to this rear group. |

Equipment and armour: men-at-arms in plate or mail with bascinets; visors lowered, restricting breathing and sight (Barker p.301) [M]. Armour about 23–27 kg (50–60 lb) (Barker p.301) [M]. Horses armoured only on the head; their backs and flanks unarmoured (Keegan pp.92–96; Strickland & Hardy) [M].

---

## 3. Terrain and formations

### 3.1 Field

- A recently ploughed, rain-soaked, muddy clay field, bounded by woods on both flanks (Tramecourt and Agincourt woods) [M].
- **Frontage between woods: 750 yd, ~690 m** (Sumption p.454 via WP; Wikipedia "Battle order") [M]. This **contradicts the brief's 900–1,200 m**. Treat 690 m as the primary target and 690–800 m as the sweep range. The brief's wider figure should be treated as an upper bound until a survey says otherwise [M].
- The woods narrowed the field and blocked outflanking by French cavalry [M].
- No elevation figures are in the sources (existing repo doc also says so) [L].

### 3.2 Density checks (X, derived from the sourced counts)

| Check | Arithmetic | Result |
|---|---|---|
| English men-at-arms across full width | 1,500 men-at-arms at 4 deep = 375 across; 690 m / 375 = 1.8 m per man | Feasible, roomy. If only 900 men-at-arms (Gesta), 225 across, 3.1 m per man: the men-at-arms could not cover the full width alone and the archers must be in front on the flanks. |
| French vanguard + main, 7,800 men at ~16 deep | 7,800 / 16 = 490 per rank; over 690 m = 1.4 m per man | This is the compression the sources describe. The mass fills the field and has no room to fight with full arms. |
| Density in the crush | The field-wide density is low (~0.5–1 man/m² over 690 m × 16 ranks × ~1.2 m depth), so the "5 men/m²" in the existing repo checkpoint C-A6 probably applies only to a local crush zone, not the whole field | Flag C-A6 (see §7). Use a local crush threshold of about 2 men/m² (X). |

### 3.3 Formation summary

- **English:** men-at-arms in three divisions, dismounted, four deep (Wikipedia, Sumption p.454). Archers on the flanks, forward, with stakes in front. Wedge or V shapes are described in popular sources only [L].
- **French:** vanguard and main battle dismounted, deep, a bowshot apart. Mounted flank wings on the outside of the vanguard. Rear mounted group leaderless.

---

## 4. Conduct narrative with per-phase detail

Times are reconstructed. The sources do not give clock times. Use relative sim time with T=0 as the English advance start. The sources give two anchors: "no fighting for roughly three hours after sunrise" (Barker p.290) and "English archers began shooting at about 300 yards" (Mortimer pp.436–439) [M].

### 4.1 Night of 24 October

- Both armies spent the night on open ground within sight of each other [M].
- The English had little shelter from heavy rain [M, secondary]. The rain is attested for the battle week; a claim that the rain fell overnight rests on popular sources and is **not confirmed** [L].
- The French waited for reinforcements (Barker p.290) [M]. Their drinking and boasting is a later embellishment [L].
- The English were ordered to silence and kept watch against French raids (secondary summary) [L].

### 4.2 Dawn and morning standoff

- Henry halted a planned retreat, moved the stakes to a new position, and set the army on the field (Keegan pp.90–91, via WP) [M]. Note: this is a major change from his original plan, so the sim should model it as an order given in the early morning.
- Standoff for about three hours after sunrise; no fighting (Barker p.290) [M].
- Henry's reason for the stakes: the *Gesta* says he "feared lest ye Frenchmen would compasse him a boute" and so placed stakes "bound wt iron sharp at both endes ... of v or vi foote" in front of the archers [M, quoted in a National Archives blog summary].

### 4.3 The English advance (T=0)

- English advance from about 1,000 m (brief; **unverified**) to about 275–300 m (about 300 yd) (Mortimer pp.436–439, via WP) [M].
- The archers and the men-at-arms advance together, and the archers shoot as they come within range (~300 yd). Shooting at this range begins the engagement [M].
- **First volley:** the English archers shot first. The French cavalry charge came after the volley (Gilles le Bouvier; Barker) [M].
- Rate of fire in this opening: see §5.

### 4.4 The French cavalry charge (T+0 to T+5 min)

- Mounted flank wings (800–1,200 mounted, per WP) charged after the first volley [M].
- **Outcome: failure.** Woods prevented outflanking; the stakes blocked the frontal approach; arrows struck horses in the back and flank, and horses unarmoured on the body went out of control (Keegan pp.92–96; Strickland & Hardy) [M].
- Wounded horses ran back through and into the advancing French infantry, scattering and trampling them (Barker p.297) [M].
- Livingston (2023, p.253, via acoup summary): "well over half" of the riders would not have made it to the English lines; this is a simulation estimate, not a primary record [L].
- Sim effect: this is the first major conduct event. Units that enter the stake zone should be stopped (checkpoint C-A4).

### 4.5 French infantry advance (~T+10 min to T+40 min) [L on timing]

- The vanguard and main battle advance on foot through the mud (existing repo timing "~11:30–12:00" is not checked against a primary text) [L].
- Walking distance from the French lines to the English line: about 250–300 m (X, from the advance distance) [M].
- Mud: "recent heavy rain had made the battlefield very muddy" (WP); men-at-arms walked through clinging clay in armour of 23–27 kg, visors down (Barker p.301) [M].
- A monk of St Denis wrote that the men sank to their knees and were exhausted before reaching the English (Barker p.303) [M].
- Crowding: the mass was pressed by arrows from both sides and by the men in front (secondary summary, Curry) [M]. The French could not use their short weapons in the crush (secondary) [L].

### 4.6 Contact and the crush (T+40 min to ~T+3 h)

- Men-at-arms contacted the English line and then were stuck in a mass 16 ranks deep (Curry 2000 p.181) [L on depth].
- Men-at-arms "could scarcely lift their weapons" (Curry p.159) [M].
- The English men-at-arms held the centre; archers at the flanks shot into the French flanks and rear until ammunition ran out (§5.3).
- Heaps of dead formed around the English standards (Gesta, Curry p.37) [M].

### 4.7 Archers join melee (after ammunition exhaustion)

- When arrows ran out, the archers dropped their bows and fought with hatchets, swords, spears and the mallets they had used to drive in stakes (WP; Curry p.159) [M].
- They attacked disordered and exhausted French men-at-arms, who could "scarcely lift their weapons" (Curry p.159) [M].
- Timing: no source gives when the ammunition ran out. Derived in §5.3.

### 4.8 Melee duration and victory (~T+3 h)

- Melee lasted about three hours (WP, no source cited) [L].
- Victory is around 15:00 (existing repo doc; not verified in this pass) [L].
- Some English men-at-arms refused to participate in the killing (Barker pp.305–308) [M].

### 4.9 Prisoner killing

- **Order:** Henry ordered the killing of most French prisoners, possibly thousands; only the highest-ranking were spared, likely for ransom (Barker pp.305–308, via WP) [M].
- **Trigger:** the *Gesta* says the French rearguard "appeared to be regrouping"; Le Fèvre and Wavrin say it was "marching forward in battle order" (Curry pp.37, 163) [M]. The trigger is a perceived renewed threat, not a battlefield event on the front line.
- Henry feared that the prisoners, who outnumbered their captors, would rearm and overwhelm the exhausted English [M, Barker/WP].
- Keegan (pp.107–112): the intent was partly to terrorise the prisoners into submission; only about 200 archers were involved and few were killed before the order was rescinded [M, via WP]. Keegan's view and Barker's differ on scale (§9).
- Number of French prisoners killed: "possibly thousands" (WP) [L].
- Prisoners captured in total: 700–2,200 (Barker pp.337–368) [M]. One secondary claim of "at least 320 identified" is not verified [L].

### 4.10 Baggage attack

- A party under Ysembart d'Azincourt with men-at-arms, varlets and about 600 peasants attacked the English baggage [M].
- Timing is disputed (start or end of battle) [L]. The sim should put it after the prisoner killing (end of battle) as a default, with the start-of-battle option as a sweep.

### 4.11 After

- Burial and count; Henry returned to England 16 Nov, London triumph 23 Nov (existing repo doc; dates from the brief and Wikipedia) [M].

---

## 5. Archery volumes

### 5.1 Rate of fire

| Figure | Source | Quality |
|---|---|---|
| 10–12 arrows per minute (experienced archer) | Popular claim; Hardy 1976 "confidently allow ten" (via forum); popular histories | [L]. Mostly a burst figure, not sustained. |
| **Six per minute** as the sustainable maximum with heavy bows ("does not like to try for more than six a minute") | Strickland & Hardy (2005, p.31), as cited in acoup and Wikipedia longbow | [M] |
| "Six or more arrows in a minute" with the sustained caveat (cannot keep the pace "for very long") | Acoup blog, citing Strickland & Hardy | [M] |
| ~7 seconds to draw, aim and loose one heavy war arrow at a moving target (~8–9/min at a stationary target) | Soar et al. 2010, via Wikipedia | [M] |
| Simon Stanley: no more than six a minute with the heaviest bows | Blog citing Strickland & Hardy | [L] |

**Sim default (X):** sustained **6 per minute**; burst **8–10 per minute** for the first 2–3 minutes of a volley-heavy phase. The repo library's longbow `rof: 8` is above the sustained figure; consider reducing to 6 with a burst mechanism (flag only, the code is not changed here).

### 5.2 Arrows carried per archer

| Figure | Source | Quality |
|---|---|---|
| 24 arrows per sheaf | Wikipedia longbow article: "war arrows ... normally of 24 arrows" (no source given) | [L] |
| 60–72 arrows at battle | Wikipedia longbow article (no source given) | [L] |
| Crown purchases: 51,350 sheaves (1,232,400 arrows) 1341–1359 | Wadge (2007) via Wikipedia | Supply figure, not per archer at Agincourt [M] |
| 48 arrows per archer | Blog claim | [L] |

**Sim default (X):** 24 arrows in the sheaf plus a further 24–48 in the bow case or on the ground, for 48–72 total. The repo library `ammo: 72` matches the top of this range; `ammo: 0.33` gives 24.

### 5.3 Total shot and exhaustion

- **Per-archer endurance:** at 6/min, a 24-arrow sheaf lasts **4 minutes**; 72 arrows last **12 minutes**. At 8/min the same lasts 3 to 9 minutes (X).
- **Battle-level volume:** with 5,000–7,000 archers at 6/min for 10 minutes: 300,000–420,000 arrows. With 48–72 arrows each, the archers' own supply is 240,000–504,000 (X). The supply, not the rate, sets the total.
- **Country Life claim:** "eight volleys in the first minute, nearly 50,000 shafts" [L, popular]. Arithmetic: 50,000 / 8 ≈ 6,000 archers at one volley per minute; consistent with the archer count but not sourced.
- **When archers ran out:** no source gives a time. Derived (X): if each archer fired continuously from the first volley at 6/min, a 24-arrow sheaf runs out in about 4 minutes. Archers must have fired intermittently (the cavalry failure, then waiting for the French infantry) or re-collected arrows (no source mentions this; do not model re-collection unless a source is found). **Sim default: archers exhaust their own arrows at about 30–60 minutes into the engagement (X), with the melee phase starting when French men-at-arms reach the line.**

### 5.4 Effect of arrows

- Against armoured men at 200–300 yd: penetration limited. Heavy war arrows at 240 yd can kill men in wrought-iron armour (Strickland & Hardy pp.272–278) [M]. Rogers: longbows may not penetrate breastplates at Agincourt, but could penetrate limb armour [M, via a secondary summary].
- Keegan's view: the main effect was on horses [M]. Horses were armoured only on the head (Keegan) [M].
- Effect on the charge: arrows striking horses caused the failure (§4.4) [M].
- Effect on infantry: "pressed together by the rain of arrows from either side" (secondary summary) [M].

---

## 6. Troop condition, leadership, and mechanisms

### 6.1 English condition

- **Sickness:** dysentery during the Harfleur siege (five weeks, Aug–Sep 1415) caused large losses; a figure of "at least a third" is from a popular site, not verified [L].
- **March:** the army marched about 260 miles (420 km) in about two and a half weeks while weakened (Mortimer pp.436–437) [M].
- **Hunger:** the army was short of food on the march (Mortimer pp.436–437) [M]. Hunger in the days before the battle is attested by the same source [M].
- Mortimer also argues that the army lost few men to illness or death on the march (p.565) [M]. This disagrees with the strongest sickness accounts (§9).
- **Sim input:** English `rest` low (about 0.3–0.4) and `experience` mixed (veteran archers, pressed men-at-arms).

### 6.2 French condition

- Well fed, confident, and in high spirits (secondary summary, with drinking and dicing embellished) [L].
- Stood in the open overnight in rain (secondary summary) [L]. Mud the next morning was severe [M].
- Men-at-arms walked in armour of 23–27 kg (50–60 lb) through mud (Barker p.301) [M]. Their `fatigue` should be higher on arrival than their `rest` suggests.
- Sim input: French `rest` high (0.7), `fatigue` set higher after the mud walk (about 0.4–0.5 at the line) (X).

### 6.3 Leaders and personalities

| Leader | Role | Evidence | Proposed sim values [X] |
|---|---|---|---|
| Henry V | Centre, overall command | Personal leadership; fought in melee and was struck on the helmet (WP, Gesta); ordered the prisoner killing (Barker) | skill 0.85, aggression 0.7, initiative 0.6, caution 0.4, charisma 0.9, obedience 0.9, courage 0.95, `leads_from_front: true` |
| Edward, Duke of York | Right division | Killed in the battle (widely reported) [L] | skill 0.5, aggression 0.7, initiative 0.5, caution 0.4, charisma 0.6, obedience 0.8, courage 0.8, `leads_from_front: true` |
| Thomas, Lord Camoys | Left division | Little personal evidence | skill 0.6, aggression 0.5, initiative 0.5, caution 0.5, charisma 0.5, obedience 0.8 |
| Thomas Erpingham | Archers | Commands archers; moves stakes with Henry (Keegan) [M] | skill 0.7, caution 0.5, charisma 0.8, obedience 0.8 |
| Charles d'Albret (Constable) | Main command | Old; advocated attack; mud drowned some knights; little conduct detail [L] | skill 0.4, aggression 0.7, initiative 0.3, caution 0.3, charisma 0.5, obedience 0.5, courage 0.8 |
| Duke of Bourbon | Vanguard | Taken prisoner [M] | skill 0.4, aggression 0.7, initiative 0.4, caution 0.3, charisma 0.6, obedience 0.6 |
| Clignet de Brébant; Louis de Bosredon | Mounted flank wings | Led the charge (Wikipedia, Barker) [M] | aggression 0.8, initiative 0.6, skill 0.4, obedience 0.4 |
| Ysembart d'Azincourt | Baggage raid | Attacked the baggage [M] | aggression 0.9, skill 0.4, obedience 0.4 |

Personality impact (X): Henry's personal presence keeps the English centre in place after the cavalry failure, and his order to kill prisoners is the decisive discretionary event. The French mounted charge is an uncoordinated order by the flank leaders, aggressive and poorly supervised.

### 6.4 Mechanisms to reproduce

1. **Stakes:** block frontal cavalry approach; cavalry that reaches them slows or stops. Keegan argues they were a chequerboard, so archers could sally through (§9). Schema gap: no stakes object (§8.6).
2. **Mud:** armoured infantry move at a fraction of dry-ground speed (C-A5).
3. **Crowding:** local crush density stops men from using weapons (C-A6, revised).
4. **Horse rout:** wounded horses scatter back into their own infantry (Barker p.297).
5. **Ammunition exhaustion:** archers switch to melee; short-weapon damage is low but reaches armour gaps (Curry p.159).
6. **Prisoner killing:** triggered by perceived renewed threat from the rear group; scale in thousands (C-A8).
7. **Command:** Henry's `charisma` aura on the centre; English men-at-arms refusing (Barker pp.305–308).

---

## 7. Per-phase checkpoints for the simulator

Times are sim time, T=0 at English advance start. Tolerance in minutes unless stated. Grades: A = must, B = should, C = nice.

| ID | Grade | Checkpoint | Target | Tolerance | Schema test |
|---|---|---|---|---|---|
| CP-A1 | A | Standoff without contact | ~3 h after sunrise (sim: T-180 to T-0) | ±30 min | `Contact` (command=french_vanguard, to=T+0, never=true) |
| CP-A2 | A | English advance from ~1,000 m to ~275–300 m before first volley | distance at T+0 | ±50 m | initial and Move orders on archer command |
| CP-A3 | A | French cavalry charge begins after the first English volley | 0–2 min after volley | ±1 min | `ScriptEntry` `when` Engaged or EnemyNear on flank cavalry |
| CP-A4 | A | No mounted unit reaches the English line at full speed; stake-blocked units still ≥50 m short at T+10 | T+10 | ±20 m | `Contact` on flank cavalry from T+0 to T+10 (never false) |
| CP-A5 | A | Armoured French infantry move at <0.5× dry-ground speed through mud over the first 10 minutes of advance | T+10 | ±10% | derived from speed (use `ground_wet` 1.0) |
| CP-A6 | A | Local crush density ≥2 men/m² for ≥30 min in the centre (revised from 5/m²) | centre | — | qualitative; check via `NoBreakInFormation` or log metrics (X) |
| CP-A7 | A | Contact lasts 2.5–3.5 h from first French step to last organised resistance | — | ±20 min | `Contact` (command=french_main, from T+40 min, to T+3h) |
| CP-A8 | A | English archers switch to melee after ammunition exhaustion (ammo multiplier) | T+30 to T+60 | ±15 min | ammo mapped (§8.2); `Engaged` on archer command |
| CP-A9 | A | Prisoner killing trigger occurs in T+2.5h to T+3.5h and results in ≥1,000 French deaths in 30 min if armed | window | ±20 min | `ScriptEntry` `when` `After` plus `Losses` of prisoner group |
| CP-A10 | A | French killed 4,000–6,500 | end | ±10% | `Losses` (side=french, min 0.25, max 0.45) |
| CP-A11 | A | English killed 100–600 | end | — | `Losses` absolute (side=english, min 100, max 600, absolute true) |
| CP-A12 | A | English win ≥95% over Monte Carlo runs | end | — | `Winner` side=english |
| CP-A13 | B | Henry's personal presence: `LeaderLost` for York occurs in melee | — | — | `LeaderKilled` (command=york, never=false) |

Notes on checkpoints:
- CP-A6 is revised. Arithmetic in §3.2: the whole-field density is low, so a 5 men/m² threshold would fail even at the historical outcome. Keep a local threshold of about 2/m² in a 50–100 m central zone (X).
- CP-A2's starting distance (1,000 m) is from the brief, not verified.
- CP-A1 and CP-A7 depend on the Barker pp.290 and Wikipedia sources.

---

## 8. Simulation parameters (mapping to `crates/sim/src/scenario.rs`)

### 8.1 Leaders

`LeaderSpec` fields: `skill`, `aggression`, `initiative`, `caution`, `charisma`, `obedience`, `courage`, `leads_from_front`, `radius`, `successor`.

- Henry V: §6.3 values; `successor`: none named in sources (use Edward Duke of York as nominal, with delay, but York dies in the melee). York: `successor: "camoys"`.
- Erpingham: `successor: null`; archers default to Camoys.
- d'Albret: `successor: "bourbon"`; Bourbon: `successor: "alencon"` (X).
- Clignet de Brébant: `successor: "bosredon"`.

### 8.2 Units and groups

`UnitGroupSpec` fields used:

| Contingent | `type` (library) | `count` / `men` | `facing` (deg, toward English line) | `formation` | `ranks` | `experience` | `motivation` | `rest` | `ammo` | `per_line` / `line_gap` |
|---|---|---|---|---|---|---|---|---|---|---|
| English archers (flanks) | `english_longbowman` | count 2 (left, right), men 2,500–3,500 each | 0 (flank facing inward/forward) | `archer_block` | 4 | 0.7 | 0.5 | 0.4 | 1.0 (72 arrows, see §5.2) or 0.33 (24 arrows) | — |
| English men-at-arms (3 divisions) | `english_man_at_arms` | count 3, men 300–500 each | 0 | `deep_mass` or `shield_wall` (library default is `shield_wall`) | 4 | 0.7 | 0.7 | 0.4 | — | per_line 120, line_gap 2.0 |
| French vanguard men-at-arms | `french_man_at_arms` | count 1, men 4,800 | 180 (toward English) | `deep_mass` | 16 | 0.5 | 0.2 | 0.6 | — | per_line 300, line_gap 1.2 |
| French main battle men-at-arms | `french_man_at_arms` | count 1, men 3,000 | 180 | `deep_mass` | 16 | 0.5 | 0.2 | 0.6 | — | per_line 190, line_gap 1.2 |
| French flank mounted | `french_knight_mounted` | count 2, men 500–600 each | 0 (outward flank) | `cav_line` | 2 | 0.5 | 0.4 | 0.5 | — | — |
| French rear mounted | `french_knight_mounted` | count 1, men 200 | 180 | `cav_column` | 1 | 0.4 | 0.1 | 0.5 | — | — |
| French crossbowmen (repo-level, not confirmed) | `french_crossbow` | men 4,000–5,000 | 180 | `archer_block` | 4 | 0.4 | 0.2 | 0.6 | 1.0 | — |
| French armed servants (rearguard) | `french_man_at_arms` or a light type | men 6,000–12,000 (sweep) | 180 | `deep_mass` | 8 | 0.1 | -0.3 | 0.3 | — | — |

Notes:
- The English `ranks` of 4 is from the sources (Wikipedia; Sumption p.454). The French `ranks` of 16 is from Curry 2000 p.181 via Wikipedia and is **low confidence** (X: consistent with the compression arithmetic in §3.2).
- The repo's `english_longbowman`: `rof` 8, `ammo` 72. The sim default rate should be 6/min sustained (§5.1).
- The `motivation` for the rearguard (-0.3) is an assumption for a leaderless group (Barker pp.281–282).

### 8.3 Orders

- English archers: `kind: Attack` with `style: Fire`; `doctrine.fire_range` about 275 m (300 yd) (sources: archers begin shooting at ~300 yd); `volleys_then_retire` not used.
- English men-at-arms: `kind: Move` to the advance position (T-0 to T+0), then `kind: Hold` at the line; `discretionary: false` for the advance.
- Henry's move of the stakes at dawn: `OrderSpec` `immediate: true` with `kind: Move` for the archers and stakes zone (schema gap, §8.6).
- French flank mounted: `kind: Attack`, `style: Shock`, `discretionary: true`. Charge order issued after the first volley via `ScriptEntry.when` with `EnemyNear` on the archer command (dist ~300 m).
- French vanguard: `kind: Attack`, `style: Shock`, `deploy: Lines`, `lines: 2`.
- Prisoner killing: `ScriptEntry` `when` `All([After {time: "T+2.5h"}, Routed or Engaged condition on the rear group])`; `kind: Attack` on the prisoner group by English reserve; this is a discretionary event.
- Baggage raid: `kind: Attack` on the baggage zone with `discretionary: true`, scheduled after the prisoner killing by default.

### 8.4 Doctrine

- English archers: `attack_style: Fire`; `pursuit: Never` (X: archers did not pursue).
- English men-at-arms: `attack_style: Shock`; `pursuit: Limited`.
- French flank cavalry: `attack_style: Shock`; `pursuit: Free` (X: aggressive leaders, Clignet's personality).
- French vanguard: `attack_style: Shock`; `pursuit: Never`.

### 8.5 Weather and terrain

- `Weather.ground_wet`: **1.0** (ploughland, Agincourt); the repo's own comment says 1.0 = Agincourt ploughland.
- `Weather.rain`: heavy rain in the days before (X); no overnight rain confirmed. Use a rain curve of about 0.7 from T-24h to T-4h, then 0.2 (X).
- `Weather.temp_c`: about 8 (X; late October, Picardy). `sunrise`: about 07:30 (X, check). Barker pp.290: "three hours after sunrise" for the standoff.
- Terrain: a field about 690 m wide between woods (§3.1), with woods as impassable or slow zones on both flanks (`ZoneSpec`, `key: false`) and the stakes zone as a `ZoneSpec` in front of the English archers (`key: true`, schema gap §8.6).

### 8.6 Gaps in the schema

- **Stakes:** no object type. Model as a zone with a movement and charge penalty for mounted units (X), with a "sallied through" gap per Keegan's chequerboard view.
- **Ammunition exhaustion and resupply:** `ammo` is a multiplier on the library magazine. No separate "sheaf" or resupply model; no re-collection of arrows.
- **Horse wounding:** no horse-specific casualty. The charge rout is modelled through `Routs` and `NoBreakInFormation` only.
- **Prisoner group:** no prisoner unit type; model as a group with `motivation` and a `Losses` checkpoint (X).
- **Archers joining melee:** no explicit switch; use `Engaged` plus ammo exhaustion (X).
- **Mud:** `ground_wet` only; no per-unit mud slowdown or armour-fatigue term.

---

## 9. Scholarly disagreements (to carry into the sim)

1. **English strength:** 6,000 (Gesta, Barker, Sumption, Rogers) vs 8,000–9,000 (Curry, Mortimer) [M]. Use 6,000 with a sweep to 9,000.
2. **French strength:** 12,000 (Curry) to 14,000–15,000 (Sumption, Mortimer, Rogers) vs 24,000–25,000 with servants (Rogers) [M]. Use 14,000 fighting, servants separate.
3. **Field width:** 690 m (Sumption, WP) vs the brief's 900–1,200 m [M]. Use 690 m.
4. **English division placement:** York right, Henry centre, Camoys left (WP, Sumption) vs Henry centre, York right, Camoys left (a different WP reading) [L]. Use WP.
5. **Stakes:** continuous barrier vs. chequerboard with sally gaps (Keegan) [M].
6. **Prisoner killing:** Keegan sees it as terror with about 200 archers and few deaths; Barker and the chroniclers see a mass killing of thousands [M]. Model the order with a scale sweep (200 archers; 1,000–3,000 deaths).
7. **English sickness:** strong sickness accounts (dysentery, hunger) vs. Mortimer's argument that illness was not decisive on the march (p.565) [M]. Use `rest` 0.3–0.4 and not a large casualty effect.
8. **Overnight rain:** popular sources vs no primary confirmation [L].
9. **Melee length:** 3 hours (WP, unsourced) [L]; Barker's timeline not checked.
10. **Missile troops:** 4,000–5,000 crossbowmen (Curry, Rogers, Mortimer per the repo doc) [L]; not confirmed in this pass.

---

## 10. Sources

- Wikipedia, "Battle of Agincourt" (read in full up to 100,000 characters, which covers the army, battle order, advance, cavalry, mud, melee, mallets, prisoners, casualties and sickness): https://en.wikipedia.org/wiki/Battle_of_Agincourt
- Wikipedia, "English longbow" (sheaf of 24, draw weights, Strickland & Hardy p.31 and pp.17–18 quotations, Soar et al. 2010, Wadge 2007): https://en.wikipedia.org/wiki/English_longbow
- Acoup, "Collections: Why Archers Didn't Volley Fire" (2025), citing Strickland & Hardy, Livingston 2023 p.253: https://acoup.blog/2025/05/02/collections-why-archers-didnt-volley-fire/comment-page-1/
- Summary of Keegan's chequerboard argument: https://history.org.uk/files/download/16093/1445441730 (secondary; search summary only)
- Country Life, "How the English won the day at the Battle of Agincourt" (popular; volleys and shafts): https://www.countrylife.co.uk/out-and-about/bring-me-my-bow-of-burning-gold-a-day-in-the-life-of-an-english-archer-167183 (search summary only)
- National Archives, "Campaign and battle" and "War cries and clashing steel" blog: https://www.nationalarchives.gov.uk/agincourt/campaign-and-battle/ and https://blog.nationalarchives.gov.uk/war-cries-clashing-steel-battle-agincourt/ (403 on fetch; search summaries only)
- Osprey blog "Agincourt 600" (advance, cavalry, melee): https://ospreypublishing.com/ca/osprey-blog/2015/agincourt-600-the-english-advance-and-the-french-cavalry-charges and https://ospreypublishing.com/us/osprey-blog/2015/agincourt-600-the-main-french-attack-and-melee (503; not read)
- Barker, *Agincourt: The King, the Campaign, the Battle* (2005; ed. 2015); Curry, *Agincourt: A New History* (2005) and *The Battle of Agincourt: Sources and Interpretations* (2000); Keegan, *The Face of Battle* (1976); Mortimer, *Fire and Sword* (2009); Sumption, *Divided Houses* (2015); Rogers (2008); Strickland & Hardy, *The Great Warbow* (2005); Livingston (2023). **Cited via the sources above; not read directly.**
- Repo: `docs/research/battles/agincourt_austerlitz.md` Part A; `crates/sim/data/medieval.json`; `crates/sim/src/scenario.rs`.

## 11. Open items to verify before use

1. Check Barker p.290 (three hours standoff), pp.297, 301, 303, 305–308, 324, 337–368 directly.
2. Check Keegan pp.90–96 and pp.107–112 directly (stakes, horses, prisoner order, archers used).
3. Check Curry 2000 pp.37, 53, 159, 163, 181 and Sumption p.454 for the front, depth, and the trigger quotes.
4. Confirm the 690 m frontage and the 4-deep English array from a primary survey or Curry.
5. Confirm the French ranks (16 deep) and missile troop numbers; the sources give them only through WP and repo doc.
6. Confirm the first-volley and cavalry-charge timings from the Osprey or National Archives pages (blocked this pass).
7. Get Strickland & Hardy p.31 directly to confirm the six-per-minute sustained figure and any sheaf or ammunition figures.
8. Recheck the Harfleur "a third" dysentery figure; it comes from a popular site.

---

## Ground, fatigue and the French advance (detailed)

Status: partial. The web search budget for this pass ran out after three queries, so the search-based items below were not followed up. Findings come from (a) Wikipedia's article text, fetched in two passes and quoted through its inline citations; (b) the Latin *Gesta Henrici Quinti* and the *Chronique de Normandie* as read through the Internet Archive scan (`henriciquintian02willgoog`), via a summarising reader, so the Latin quotations below need checking against the printed edition; (c) the existing sections above. Not read directly in this pass: Monstrelet, Waurin, Le Fèvre, the Saint-Denis chronicle, Juvénal des Ursins, Curry, Barker, Keegan, Sumption, Strickland & Hardy. Those are cited below only as the Wikipedia article or the summaries cite them.

Two source-attribution problems to fix before use: (1) the crowding figure of "about 16 ranks" is cited by Wikipedia to Rogers 2008 p.63, while §2.2 and §8.2 of this file attribute 16 ranks to Curry 2000 p.181; (2) the prisoner-order trigger in §4.9 says the *Gesta* describes the rearguard "regrouping", but the Latin text read here describes a fresh attack from the rear (see item 9 below). Check both against the books.

### 1. State of the ground

- **Surface:** a recently ploughed field between woods. Wikipedia: "The recently ploughed land hemmed in by dense woodland favoured the English" (Wason 2004, p.74; Holmes 1996, p.48) [M].
- **Rain:** "Recent heavy rain had made the battlefield very muddy, proving very tiring to walk through in full plate armour." Wikipedia gives no inline citation for this sentence [L]. The sentence is about the rain before the battle, not a confirmed overnight downpour (see §4.1, which is still unconfirmed) [L].
- **Depth:** the French monk of St Denis: the men were "marching through the middle of the mud where they sank up to their knees". Wikipedia gives no inline citation; this file's §4.5 attributes it to Barker p.303 [M for the quote, L for the page].
- **Chronique de Normandie** (1414–22, English translation in the volume read; not one of the sources in the brief): the ground "was so soft that the French foundered in it", and the foundering, with broken horses, stopped them rejoining the battle. Wording as the summariser rendered it from the Old French ("estoint en la terre si molle quilz y fondoint") [M for the sense, L for the exact wording].
- **Woods:** both flanks wooded; the woods narrowed the field and limited the French flanking move (§3.1) [M].

### 2. Distance walked by the French infantry

- Barker 2015 p.301, via Wikipedia: the French "had to walk a few hundred yards (metres) through thick mud" [M].
- The repo's "250–300 m" (§4.5) is an inference from the battle-line geometry and is not a direct quote. It is consistent with "a few hundred yards" [X].
- The French vanguard stood about a bowshot ahead of the main battle (§2.2) [M]. The distance from the main French line is not given in any source read here.
- **Time taken:** no source read here gives a duration for the walk. The repo's "T+10 to T+40 min" (§4.5) and "11:30–12:00" are unchecked [L]. Keep them as sim assumptions [X].

### 3. Walking or running

- Every source read here says the French walked, marched, or advanced on foot. No source read here says they ran [M, from absence]. Armour weight and the mud make a run implausible for the men-at-arms [X].
- The Gesta and Chronique describe the advance as "marching" or in battle order, but the "battle order" phrase in Le Fèvre refers to the rearguard, not the vanguard (§4.9) [M].

### 4. Weight of armour

- Men-at-arms in plate or mail with bascinets, visors lowered: "armour weighing 50–60 pounds (23–27 kg)" (Barker 2015 p.301, via Wikipedia) [M].
- Horses armoured on the head only (§2.2; Keegan pp.92–96) [M].
- Per the existing repo, the armour weight is for the full harness and is not a measured figure from the period [X].

### 5. State on arrival

- Monk of St Denis: men were "overcome with fatigue even before they advanced against the enemy" (Wikipedia, no inline citation) [L on the wording, M on the sense].
- Curry 2000 p.159, via Wikipedia: men-at-arms "finally engaged the English line" and "could scarcely lift their weapons" [M].
- "Exhausted French men-at-arms were unable to get up after being knocked to the ground" (Wikipedia, no inline citation) [L]. This matches the sim's "unable to rise" state but is not confirmed by a primary text read here.
- Sim input (X): fatigue 0.4–0.5 at contact (§6.2), with a state for men down and unable to rise, which lasts for the melee.

### 6. Pressure of the following ranks

- About 16 ranks each side: Rogers 2008 p.63, via Wikipedia (§2.2 of this file cites Curry p.181; see attribution note above) [M/L].
- Monk of St Denis: the men "so tightly packed that those who were in the third rank could scarcely use their swords" (Wikipedia, footnote unresolved in the fetched text) [M].
- Rogers 2008 pp.95–98, via Wikipedia: in such a "press" of thousands, many could have suffocated in their armour [L, speculative].
- Gesta (Latin, chapter XIII, chapter number inferred from the surrounding text): the French were in three squadrons, attacking at the points where the banners stood (summary of the Latin) [M for the structure, L for the wording].

### 7. Funnelling away from the archers toward the English men-at-arms

- Wikipedia: the French engaged the English men-at-arms "before being rushed from the sides by the longbowmen" (no inline citation) [L].
- Gesta (Latin, via summary): archers "pierced and drove arrow points into the flanks" (*transfixerunt et immiserunt telorum aculeos per latera*) [M for the sense, L for the wording].
- Chronique de Normandie: the arrow-shot "came so hard that they were forced back among their own men" (the mounted vanguard) [M].
- The sim's funnelling mechanic (§6.4, item 1; §8.5 stakes zone) fits these sources. No source reads a deliberate French "funnel" as an intended tactic; the sim should model it as a consequence of the stakes, the woods and the archer fire [X].

### 8. What the archers did

- **Stakes:** Wikipedia: archers "drove pointed wooden stakes, or palings, into the ground at an angle to force cavalry to veer off" (no inline citation). The Gesta says the stakes were "bound with iron, sharp at both ends ... of five or six feet" (§4.2 above) [M].
- **Flank fire:** Wikipedia: "the longbowmen on the flanks continued to shoot, now at close range" (no inline citation). Gesta (Latin, via summary): archers shot into the flanks (see §7) [M].
- **Melee tools:** Gesta (Latin, via summary): once arrows ran out the English struck with "axes, stakes, swords and the points of the lances" (*arreptis securibus, palis, gladiis et lancearum ... acuminibus*) [M for the list, L for the wording]. The mallet appears only in the monk of St Denis (Wikipedia: "hatchets, swords, spears and the mallets they had used to drive their stakes in", no inline citation) [L]. §4.7 attributes the mallets to Curry p.159 via Wikipedia; that is not confirmed here.
- **Joining the melee:** no source read here gives the time the archers left their bows. §5.3 of this file (exhaustion at T+30–60 min) is an inference [X].

### 9. Duration of the melee and the prisoner trigger

- **Melee:** "The fighting lasted about three hours" (Wikipedia; no citation) [L]. Matches §4.8 and §9 of this file.
- **Prisoner order (Chronique de Normandie):** the English feared "that they should be again attacked" by the people of the King of Sicily (Louis of Sicily's troops, arriving late). A proclamation ordered "each man should put to death his prisoner, except the nobles" [M].
- **Prisoner order (Gesta, Latin, via summary):** the killing was ordered "without regard to persons". The text says it followed a new attack: "a clamour arose, and a fresh, enormous enemy cavalry force attacked from the rear" (*bellum equestre posterius hostium in incomparabili et recenti multitudine*). The summary says the English had been separating the living from the dead to hold prisoners for ransom [M for the sense, L for the wording].
- **Implication for the sim (§4.9, CP-A9):** the Gesta and Chronique both describe a perceived renewed threat (a new attack or the arrival of Sicilian troops) as the trigger, not a "regrouping" rearguard. Update the trigger wording in §4.9 once the Latin is checked. The sim's trigger design (rear-group state) still fits, provided the rear group is shown as an attack threat.

### 10. Casualties (from the sources read here, via Wikipedia)

- French killed: "around 6,000 of their fighting men" (Curry 2000 pp.38, 121, 127; Curry 2006 pp.187, 192, 233, 248; Sumption 2015 pp.459, 461) [M]. The repo's CP-A10 band of 4,000–6,500 (§7) is consistent.
- English killed: "at least 112 Englishmen killed in the fighting" (Barker 2015 p.324) [M]. Monstrelet: 600 [M, secondhand]. Wavrin: 1,600 "men of all ranks" (no inline citation) [L].
- The repo's CP-A11 band of 100–600 (§7) brackets the Barker and Monstrelet figures but excludes Wavrin. Keep as is, and note Wavrin as an outlier [M].
- Prisoners: 700–2,200 (Barker 2015 pp.337, 367, 368) [M].

### 11. Changes suggested for the main sections (not made here)

1. §2.2 and §8.2: change the "16 ranks" attribution to Rogers 2008 p.63, or confirm Curry p.181 directly.
2. §4.9 and CP-A9: rewrite the prisoner trigger from "regrouping" to the Gesta/Chronique wording, after the Latin is checked.
3. §4.5: the mud depth "knees" quote is Wikipedia's, not a direct quote from Barker p.303; check before use.
4. Add the Chronique de Normandie as a source in §1 (it is not in the list).
5. §4.7 and §8.6: the mallet attribution is Wikipedia's (via the monk of St Denis); Curry p.159 is cited only for "scarcely lift their weapons".

### 12. Sources used in this section

- Wikipedia, "Battle of Agincourt" (two passes, text as fetched): https://en.wikipedia.org/wiki/Battle_of_Agincourt
- Wikipedia, "Gesta Henrici Quinti" (the page does not give battle detail; used for the edition only): https://en.wikipedia.org/wiki/Gesta_Henrici_Quinti
- Latin *Gesta Henrici Quinti* with *Chronique de Normandie*, Internet Archive scan `henriciquintian02willgoog` (the text was read through a summarising reader, chapters around XIII and the Chronique's 1415 entry; verify quotes): https://archive.org/stream/henriciquintian02willgoog/henriciquintian02willgoog_djvu.txt
- Barker 2015, Curry 2000 and 2006, Sumption 2015, Rogers 2008, Wason 2004, Holmes 1996, Mortimer 2009, Keegan 1976: cited only as quoted by Wikipedia; not read directly.

---

## Verification pass (realism review, rvM, 2026-11)

Monstrelet's chronicle (Johnes translation, 1840, vol. I) was read for the battle at deremilitari.org [V]:
- The French "remained until between nine and ten o'clock in the morning" in battle order; the English, "seeing the enemy not inclined to advance, marched toward them in handsome array" [V].
- The French van: "about eight thousand helmets, knights, esquires, four thousand archers, and fifteen hundred crossbows"; the main battle the same; "the rearguard consisted of the surplus of men-at-arms" under the counts of Marle (and others) [V]. Two mounted wings of 1,500 and 800 men-at-arms, of which only "seven score" actually charged; the horses wounded by the archers "galloped on the van division and threw it into the utmost confusion" [V].
- Monstrelet has Henry place "the archers in front, and the men-at-arms behind them", each archer planting a stake [V]. This differs from the flank-and-wedge array the scenario uses (Burne, Curry [S]); the scenario is unchanged and the conflict is noted.
- The press: "excepting the front line, the enemy could not raise their hands against them"; the French were "forced back on some lands that had been just sown with corn" [V].
- **The rearguard:** "The whole rear division being on horseback, witnessing the defeat of the two others, began to fly"; Marle, Fauquembergues, Louvroy and du Chin "had with some difficulty retained about six hundred men-at-arms, with whom they made a gallant charge on the English; but it availed nothing, for they were all killed or made prisoners" [V]. The scenario had the whole rearguard foot attack as soon as the main battle was engaged; it is now split (see grading/agincourt.md section 7).
- Field width: Monstrelet gives none. Wikipedia (citing no source for the figure) gives 750 yd (690 m) for the part of the defile the English held [S]; Burne's 940 yd (about 860 m) is repeated in popular accounts [S]. The scenario keeps 690 m; the keyframe sd spans both.
