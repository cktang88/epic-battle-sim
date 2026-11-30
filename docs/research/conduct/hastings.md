# Conduct research: Battle of Hastings (14 October 1066)

Purpose: per-contingent conduct inputs and per-phase validation checkpoints for the battle simulator. This complements `docs/research/battles/cannae_hastings.md` (strengths, timeline, casualty bands) by adding unit-level detail, the conduct narrative, and schema mapping.

Confidence tags: [H] high, [M] medium, [L] low or contested, [X] inference or assumption made for the sim (not in a source).

Source access note: primary texts (Gesta Guillelmi, Carmen de Hastingae Proelio, Wace, Bayeux Tapestry) were read only through secondary extracts and translation fragments. The Davis & Chibnall Gesta (OMT 1998), Barlow Carmen (Clarendon 1999), Lawson (2002), Marren (2003), Gravett (2000), and Morillo (1996) were not fetched directly; page numbers below come from secondary summaries that cite them. Several fetches were blocked (English Heritage and Historic England battlefield reports returned 403, 403, or empty pages). Every page or chapter citation in this file should be checked against the printed book before use as a validation input.

---

## 1. Sources and what each can support

| Source | Date | What it gives for conduct | Reliability |
|---|---|---|---|
| William of Poitiers, *Gesta Guillelmi* II.16–23 | c. 1071–77 | Norman order (archers, infantry, knights), English position on the hill, Breton flight, feigned flight, duke unhorsed and raises helmet, Harold's death in passing | Partisan (Duke's chaplain). Best narrative of Norman order. Breton flight placed on the **left**. |
| *Carmen de Hastingae Proelio* (Guy of Amiens) | c. 1067 (Barlow) | Crossbowmen "destroyed the shields as if by a hail-storm" (l. 411–412); Bretons on the **right** (l. 413–420); English dismount and leave horses to the rear (l. 373–384); Gyrth slain by William (l. 478); battle ends at evening (l. 557–562) | Partisan, poetic, hyperbolic (claims 10,000 French dead). Useful for conflict with WP on Breton placement. |
| Anglo-Saxon Chronicle (MS D and others) | to c. 1100 | "There were slain King Harold, and Earl Leofwine his brother, and Earl Gyrth his brother"; Florence of Worcester adds "about twilight" | Terse, English-side, reliable on who died and roughly when. |
| William of Jumièges (VII.15) | c. 1070s | Engagement "at the third hour of day", carnage "until nightfall" | Secondary; time anchor. |
| Wace, *Roman de Rou* (ii.218–9, 278) | c. 1160–74 | Many English killed when Normans drew them down; "whether he died of that blow I know not" (Harold) | Late, but source of the arrow-to-eye tradition only indirectly. |
| Bayeux Tapestry | c. 1070s–80s | Archers in lower border; Gyrth and Leofwine falling; a figure with arrow in eye labelled as Harold's death | Pictorial; 19th-c. restoration of the arrow area is disputed. |
| Lawson, *The Battle of Hastings 1066* (2002) | modern | Tactical reconstruction; Norman density and feigned-flight argument | Not fetched directly. |
| Marren, *1066* (2003) | modern | Casualties (2,000 Norman / 4,000 English), march and rendezvous, Harold's death sources | Cited via summaries. |
| Gravett, *Hastings 1066* (Osprey, 2000) | modern | Divisions (Bretons under Alan the Red), feigned flight dating | Cited via summaries. |
| Licence (*The-Past* feature "Hastings Revisited") | modern | Argues three popular "facts" are myths: forced march north-and-back, feigned retreat, arrow to eye | Paid article; only introduction read. |
| Morillo (ed.), *The Battle of Hastings: Sources and Interpretations* (1996) | source-critical | Edition of the source texts with commentary | Not fetched. |

---

## 2. Order of battle and contingents

### 2.1 English (Harold Godwinson)

Total: **5,000–13,000 [L]**; most modern work favours **7,000–8,000** (Gravett pp.28–34; Marren p.105, as cited by Wikipedia). Contemporary Norman figures run to 400,000 (Wace) and 1,200,000 (Carmen), and are not usable. Two-thirds of the army is fyrd; the huscarl core is small.

| Contingent | Leader | Strength [conf.] | Equipment | Armour | Formation | Notes |
|---|---|---|---|---|---|---|
| Huscarls (household) | Harold (personally, with brothers Gyrth and Leofwine in the same sector per sources) | ~1,000–1,500 [L] (X: 1,200 for sim) | Two-handed Danish axe (most), some spear and sword | Mail or quilted/padded body armour, helmet, kite/round shield [M] | Shield wall, closest to the standard on the crest | Stamford Bridge veterans; best quality. Gyrth and Leofwine both fell (ASC, Tapestry). |
| Select fyrd | Gyrth / Leofwine (sources differ on who held which sector) [L] | ~3,500–5,000 [X] | Spears, javelins/throwing spears, shield; some axes | Light or none; leather/padded [M] | Shield wall, behind and beside the huscarls | Arrived in stages; Devon/Cornwall contingents reached Caldbec only on the evening of 13 October [M, Wikipedia summary]. |
| Levy and light troops | Local thegns | ~500–1,000 [X] | Javelins, slings, few bows | none | Rear of the wall or on the flanks | "Composed almost entirely of infantry and had few archers" (Wikipedia). Archery "not significant" [M]. |

Harold's army is the defending mass. The sim should not model it as a single element. The sources give no Harold-only command structure beyond these sectors.

### 2.2 Norman / Franco-allied (Duke William)

Total: **7,000–12,000 [L]** (Bennett 7,000–8,000; Gravett 7,500; Marren 10,000 incl. 3,000 cavalry; Lawson 10,000–12,000). **The sim should use 8,000–10,000 as the working band and sweep the range.**

Three divisions [M], with the Breton placement contested:

| Division | Commander (per Wikipedia/Gravett) | Composition | Source conflict |
|---|---|---|---|
| Left | Alan the Red (Gravett p.64) | Bretons, plus Angevins, Poitevins, Maine men (Gravett) | WP: Bretons on the left (Gesta II.17). Carmen: Bretons on the right (l.413–420). |
| Centre | William (duke), with kinsmen and household | Normans, household knights, Odo of Bayeux present (mace, mail) | Consistent. |
| Right | William fitzOsbern and Eustace II of Boulogne | Franco-Flemish, Picard, Boulogne men | Consistent in Gravett. |

Within each division the Gesta describes a three-tier order (II.16): **archers and crossbowmen in front**, then **infantry with heavier mail**, then **knights at the rear** (editorial reading of the Gesta by the dot-domesday extract; Carmen l.337–344: "He dispatched the foot in advance to open the battle with arrows"). Cavalry is held back until the infantry and archers have fired and the English have been drawn to fight there (Gesta II.17, "spurning to fight at long range, they challenged the event with their swords").

| Contingent | Leader | Strength [conf.] | Equipment | Formation | Notes |
|---|---|---|---|---|---|
| Archers and crossbowmen (Norman, Flemish, Breton mix) | Not named by sources; assume under division commanders | ~1,000–2,000 [X] (sources give "large numbers"; no count) | Shortbow and crossbow; light protection | Skirmish or archer block, in front, firing over the infantry at high angle later | The English have "very few archers" (Wikipedia); the Norman advantage is real [M]. |
| Heavy infantry | Under each division | ~2,000–3,000 [X] | Mail tunic, spear, sword, shield | Dense mass, 1st tier after archers | Gesta: "other infantry more heavily armed with mail tunics". |
| Mounted knights | William (centre), Alan, fitzOsbern/Eustace | ~2,000 [L] (Bennett 1,000–2,000; Marren 3,000) | Mail hauberk, kite shield, lance, sword | Reserve, then sequential charges | Failed to break the shield wall in repeated charges. |
| Odo's household and ducal guard | William / Odo | small | Mail, mace (Odo) | Centre | Tapestry shows Odo with mace. |

**Sim note (X):** the sources do not say what fraction of each division was archers. The default split for the sim: archers 15–20% of Norman men, heavy infantry 30%, knights 25–30%, remainder light/levy.

---

## 3. Terrain and formations

### 3.1 Senlac ridge and approaches

- The Norman army approached from the south (from Hastings, 7 miles / 9 miles depending on source); English sat on the crest at Senlac, between Caldbec Hill to the north and Telham Hill to the south [M, Marren p.101 via Wikipedia].
- Ridge crest length **700–800 m** [M, existing repo doc]. English Heritage's battlefield report, through a secondary summary, gives the English front rank as occupying "barely 700 yards" [M]. (Note the existing repo doc and this summary agree in order of magnitude.)
- Slope: a steep ascent over several hundred metres. The existing repo doc gives 30–40 m relative height over 400–500 m approach [L]. Gravett p.91 says the slope has been reduced by later abbey construction; the sim should use the reconstructed (pre-abbey) slope, not the modern one.
- Flanks: wet ground and woodland. The sources agree the English flanks were protected by woods and marsh (Bennett p.40). **No source gives Norman cavalry in the marsh** (searched, not found); treat any marsh-bog effect on cavalry as X.
- Visibility and wind: not in the sources.

### 3.2 English formation

- **Shield wall on the crest**, with the huscarls and house-troops concentrated near Harold's standards and the fyrd on either side. Javelins and throwing spears used from behind the wall.
- Frontage: about **700 yd (~640 m)** for the front rank [M].
- Front-rank density: roughly **1,000 men** in the front rank [M, English Heritage via summary, as cited]. That gives about **1.4 men per yard, i.e. ~0.6–0.7 m per man**, which is consistent with a tight shield wall (X: 0.6–0.8 m).
- Depth: one source says ~10 ranks [L]. Derived check (X): 7,000 English / 800–1,070 men per rank ≈ **6–9 ranks**. The sim should set ranks 6–9 for the wall, with the rear ranks unable to strike (see §5.4).
- Dismounted: all the men dismounted at the start; horses left in the rear (Carmen l.373–384) [M].

### 3.3 Norman formation

- Three divisions on the lower slope, facing the crest.
- The Norman frontage is not given in the sources. **X:** assume 700–900 m for the line, so it roughly matches the English wall. The sim should expose this as a parameter.
- Archers in front, infantry behind, knights in reserve. Knights advanced in sequential charges.

---

## 4. Conduct narrative with per-phase detail

Times are reconstructions. The one hour-anchor in the sources is "the third hour of day" (William of Jumièges, ~09:00 by Roman hours from dawn) [M]. Sunrise 06:48, sunset 16:54, twilight after 17:00 [M, Lawson pp.212–213 and Marren p.114 via Wikipedia].

### 4.1 Night of 13 October and dawn (14 October)

- **Norman army:** William kept his men armed through the night (William of Jumièges, via Lawson p.183) [M]. Dispositions set at dawn; William rides to his divisions.
- **English army:** Harold's force reaches Caldbec Hill on the evening of 13 October; units arrive piecemeal. Devon and Cornwall men reach the hill that evening and sleep [M]. Harold moves to Senlac at dawn on the 14th [M, sources differ].
- **Sim note:** the piecemeal arrival of the fyrd is a real conduct input. Model it as staggered availability (see §6).

### 4.2 Morning, 09:00–10:00: archery and first attacks

- Norman archers and crossbowmen advance first, "to open the battle with arrows" (Carmen l.337–344) [M]. They fire up the slope.
- **Archery effect against the wall:** most arrows hit shields or fly over. Uphill fire is inefficient for the Normans; volleys arc over their own infantry because the archers stand behind the front line (summary of Gesta and English Heritage) [M]. The crossbowmen "destroyed the shields" per the Carmen, a poetic claim [L].
- **Norman infantry** then advances in the centre and right. The English wall holds.
- **Norman knights** charge after the infantry attack; they come to the wall and are checked. Gesta II.17: the knights "spurned to fight at long range" and fought at sword distance [M].
- The narrative sources agree that the English wall held through the first assaults and that the Norman early attacks did not break it [M].

### 4.3 Breton flight, ~10:00–11:00 (dating [L])

- Gesta II.17: "Terrified by this ferocity" the footsoldiers, the Breton knights, and the auxiliaries on the left wing "are driven back" (WP places the Bretons on the left; the Carmen puts them on the right) [M].
- **Cause:** William of Poitiers attributes the rout to the English defence; Wace and later sources point to Breton lack of discipline and an English pursuit. Modern sources treat the Breton retreat as real rather than feigned [M]. Some earlier secondary summaries (including the existing repo doc) describe a deliberate feint; that is not what the primary narrative says.
- The Breton division broke in roughly an hour of fighting (general summary) [L]. Existing repo doc gives 10:00–10:30; not checked against a primary text.
- **Pursuit:** English units ran down the slope after the Bretons. They left the crest. This is the first breach of the wall, and the key event for the sim.

### 4.4 Rumour of William's death and the counter-attack, ~11:00

- Rumour spreads that the duke is dead (WP, widely repeated). William unhelmeted, rides along the line, and shows himself: "Look at me. I am alive, and with God's help I will conquer" (WP, as quoted in the uchicago extract). [M]
- William's knights then counter-attack, catching the disordered English pursuers on the lower slope and cutting them down [M, Gesta and Lawson summary].
- Sim effect: the Norman counterattack destroys the English pursuit within ~30–60 min (existing CP-H3, keep as tolerance window 20–60 min [X]).

### 4.5 Feigned flights, ~12:00–15:00

- William of Poitiers says the Normans used feigned flight **twice** (Gravett pp.72–73). The Carmen describes a similar manoeuvre: "The Normans fled, their shields covered their backs!" (l.441–444) [M].
- Each feigned flight drew English units down from the crest. Those units were ridden down. Gesta II.18–19: the Normans "surrounded some thousands of those who had pursued them" [M].
- Henry of Huntingdon's "large ditch, cunningly hidden" is a later embellishment, and the Licence argument treats the feigned flight as possibly invented after the battle [L]. **The sim should keep feigned flight but treat its timing and count as uncertain.**
- Timing: no source gives an hour. Gravett: "a lull probably in the early afternoon" [L]. Existing repo CP-H4 (12:00–15:00) is the best-supported window.
- Effect on the wall: the wall thins over time as men are drawn off. Sources agree the English line did not break at this stage.

### 4.6 Afternoon, ~15:00–16:30: attrition and the English brothers

- The Norman archers now fire higher into the English mass (summary; "high-angle" fire) [L]. Some sources say the English were pinned in place by this.
- Gyrth and Leofwine are both killed (ASC; Bayeux Tapestry label "Here fell Leofwine and Gyrth, brothers of King Harold"). Timing contested: Gravett and Tapestry suggest they fell near a hillock during a pursuit; WP says their bodies were found near Harold's, implying late death. Carmen says William killed Gyrth "hewing him limb from limb" (l.478; a partisan claim) [M].
- **Sim note:** the brothers are the English sub-commanders. Their deaths reduce the sub-command structure; this is the cohesion-loss condition to model (Marren pp.127–128: early deaths may have pushed Harold to fight on) [L].

### 4.7 Harold's death, ~16:30–17:30 (twilight) [L on mechanism, M on timing]

- **Timing:** ASC MS D with Florence of Worcester: "about twilight" [M]. Carmen: "It was evening" (l.557–562). William of Jumièges: carnage until nightfall. Sunset 16:54 (Lawson pp.212–213). The best-supported window is **16:30–18:00**, which is later than the existing repo doc's 15:00–18:00 range.
- **Mechanism:** unknown. Arrow to the eye: earliest written source Amatus of Montecassino (1080s); repeated by William of Malmesbury and Wace; Bayeux Tapestry shows a figure with arrow in eye labelled as the king's death, but the restoration complicates it. Carmen says William killed Gyrth, not Harold. Licence and Rex: arrow account is not secure. Ian Walker (cited by Gravett) finds an arrow probable but a knight's blow possible [L].
- **Sim outcome:** Harold dead, English leadership collapses, the remaining wall breaks. The outcome is robust to mechanism (existing repo note 4 agrees).

### 4.8 Collapse and pursuit, ~17:00 to dusk

- Remaining English retreat north-west; Norman cavalry pursue into the dark.
- WP and Carmen describe the English dead piled in heaps around the standards. The Carmen claims "ten thousand" French dead (partisan hyperbole, not used).

---

## 5. Troop condition, leadership, and mechanisms

### 5.1 Harold's army: force march and condition

- **Contested.** The traditional account has Harold's army forced north to Stamford Bridge (25 September), then marched ~200 miles south in roughly two weeks, averaging ~27 miles/day (Wikipedia citing Marren pp.93–94, Huscroft p.124).
- Licence argues the march was "less dramatic than traditionally told": the army that beat Harald Hardrada had partly disbanded, and Harold and the housecarls rode south at a pace that was rapid but not exceptional [M, The-Past summary].
- **The brief's "force-marched" condition is supported only by the traditional account.** The sim should use a moderate fatigue for the huscarls (rest 0.5) and a lower rest for the fyrd that arrived in the 24 hours before the battle (rest 0.4) [X].
- Drill and quality: the housecarls are the best-quality English infantry; fyrd are levies with low discipline (quality 0.5, discipline 0.3 in the repo library [repo file: crates/sim/data/medieval.json]).

### 5.2 Norman army: condition

- Armed through the night of 13 October (William of Jumièges). Provisioned from the sea-crossing. No source reports Norman hunger or sickness on the day.
- Norman knights had been fed and rested before the battle [X, inferred from the stay at Hastings].

### 5.3 Leaders and personalities

| Leader | Role | Evidence | Proposed sim values [X] |
|---|---|---|---|
| William, Duke of Normandy | Centre, overall command | Rallies the line by unhelmeting; fights in person; directs feigned flights (WP) | skill 0.9, aggression 0.6, initiative 0.6, caution 0.3, charisma 0.9, obedience 0.8, courage 0.95, leads_from_front true |
| Alan the Red | Left division (Breton) | Gesta blames Breton flight; his men broke; little personal evidence | skill 0.5, aggression 0.5, initiative 0.4, caution 0.5, charisma 0.5, obedience 0.6, courage 0.7 |
| William fitzOsbern / Eustace of Boulogne | Right division | Eustace's banner (papal gonfanon) noted in WP; little else | skill 0.6, aggression 0.6, initiative 0.5, caution 0.5, charisma 0.5, obedience 0.7 |
| Odo of Bayeux | Present, mace | Tapestry; WP mentions him | skill 0.5, aggression 0.6, charisma 0.6 (ordinary) |
| Harold Godwinson | English commander, on the crest | Fought in the wall, died there; no conduct decisions attested after the wall held | skill 0.6, aggression 0.4, initiative 0.4, caution 0.6, charisma 0.8, obedience 0.8, courage 0.9, leads_from_front true |
| Gyrth, Leofwine | English sub-commanders | ASC; both killed | skill 0.5, leads_from_front true, charisma 0.5 |

Personality impact: William's personal presence stabilises the Norman line after the Breton rout. Harold's wall holds for hours; his death is the decisive event. The sim should check that the English collapse depends on the leader-death event (checkpoint CP-H6), not on attrition alone.

### 5.4 Mechanisms to reproduce

1. **Shield-wall density and depth**: the wall holds with ranks 6–9 and fewer than half the men engaged at once (the rear ranks are blocked). A density model is needed (X: ~0.6–0.8 m per man).
2. **Uphill archery**: Norman fire is less effective against the wall than on flat ground; high-angle fire later is more effective. Model with a slope penalty on Norman missile effect until the lull (§4.5).
3. **Breton flight and pursuit**: a single flank unit routs, the English pursuers leave the crest, and a counter-attack destroys them on the slope.
4. **Feigned flight draws**: each feint triggers pursuit by a subset of the fyrd; the wall thins.
5. **Leader death**: Harold's death triggers collapse within 15–30 min (repo CP-H6). Gyrth and Leofwine deaths reduce sub-command cohesion.
6. **Piecemeal arrival**: the fyrd arrive in the 24 hours before the battle; reserves become available over time.

---

## 6. Phase durations, casualties and causes

### 6.1 Phase durations (reconstructed)

| Phase | Clock (reconstructed) | Duration | Confidence |
|---|---|---|---|
| Deployment and archery prelude | 06:00–09:00 | ~3 h | [M] (start from "third hour of day" anchor) |
| First assaults, wall holds | 09:00–10:00 | ~1 h | [M] |
| Breton flight and English pursuit | 10:00–11:00 | ~1 h | [L] |
| Counter-attack and William's helmet | 11:00–11:30 | ~30 min | [L] |
| Feigned flights and English losses | 12:00–15:00 | ~3 h | [L] |
| Attrition, brothers killed | 15:00–16:30 | ~1.5 h | [L] |
| Harold dies, collapse | 16:30–17:30 | ~1 h | [L] |
| Pursuit to dusk | 17:30–18:30 | ~1 h | [L] |

### 6.2 Casualties

| Side | Source value | Sim band | Notes |
|---|---|---|---|
| English dead | ~4,000 (Marren p.147, as summarised) [L]; Wikipedia: ~50% of named English | 3,000–5,000 | Named English heavily reduced; the English army largely destroyed. |
| Norman dead | ~2,000 (Marren p.147) [L]; Orderic 15,000 of 60,000 (exaggerated) | 1,500–3,000 | Norman noble losses about 1 in 7 named Normans (Wikipedia). |
| English leaders | Harold, Gyrth, Leofwine dead | — | All three dead [H]. |

Casualty causes (X, derived from the narrative): English losses in phases 4.2–4.5 mostly from pursuit by cavalry on the slope and from missile fire on a non-moving mass; losses in 4.6–4.8 from the wall breaking and being run down.

### 6.3 Outcome

Decisive Norman victory. Harold dead; English army destroyed. Battle Abbey founded on the site (c.1070).

---

## 7. Per-phase checkpoints for the simulator

Times are sim time from 06:00 unless stated. Tolerance is given in minutes or as a fraction. Grades: A = must, B = should, C = nice.

| ID | Grade | Checkpoint | Target | Tolerance | Schema test |
|---|---|---|---|---|---|
| CP-H1 | A | Norman archers open fire on the English wall | ~09:00 | ±30 min | Contact/Engaged condition on archer command |
| CP-H2 | A | English wall holds through first hour with losses < 10% | 09:00–10:00 | losses ≤ 10% | `Losses` (side=english, at=10:00, max 0.10) |
| CP-H3 | A | Breton (left) division routs | 10:00–11:00 | 30 min | `Routs` (command=bretons, from 10:00 to 11:15) |
| CP-H4 | A | English pursuit leaves the crest and is destroyed by Norman counter-attack | within 20–60 min of Breton rout | 20 min | `Routs` on the pursuing command; `Losses` on it |
| CP-H5 | B | Norman feigned flights occur, count 2 (WP) | 12:00–15:00 | ±60 min | `Contact` sequence on the feigning command; count via script |
| CP-H6 | A | English wall density drops measurably between 10:00 and 15:00 | rear rank count falls | qualitative | `Losses` at 15:00 (side=english, min 0.25) |
| CP-H7 | A | Gyrth and Leofwine killed before Harold | both within 16:00–16:30 | 45 min | `LeaderKilled` on each sub-command |
| CP-H8 | A | Harold killed at twilight | 16:30–18:00 | 45 min | `LeaderKilled` (command=harold, from 16:30, to 18:00) |
| CP-H9 | A | English army breaks within 30 min of Harold's death | 16:30–18:30 | 30 min | `ArmyBreaks` (side=english, from 16:30, to 18:30) |
| CP-H10 | A | Norman dead < 30% of Norman force | end | absolute 3,000 | `Losses` (side=norman, max 0.30) |
| CP-H11 | A | English dead 3,000–5,000 | end | ±20% | `Losses` absolute (side=english, min 3000, max 5000, absolute true) |
| CP-H12 | A | Norman victory | end | — | `Winner` side=norman |
| CP-H13 | B | Harold's army fatigue higher than Norman at 14:00 | — | qualitative | `FatigueAbove` on english front |

Notes on checkpoints:
- CP-H3 uses 10:00–11:00. The existing repo doc has this window; the source support is weak.
- CP-H8 replaces the earlier 15:00–18:00 window; twilight is the only attested anchor.
- CP-H5 (feigned count) should not fail the run; treat as B.

---

## 8. Simulation parameters (mapping to `crates/sim/src/scenario.rs`)

### 8.1 Leaders

`LeaderSpec` fields are `skill`, `aggression`, `initiative`, `caution`, `charisma`, `obedience`, `courage`, `leads_from_front`, `radius`, `successor`.

- William: see §5.3. `successor`: none in the sources; the Norman line is commanded by fitzOsbern/Eustace as the next senior (X).
- Harold: `leads_from_front: true`; `successor`: none (English command collapses; set the successor to Gyrth, but with a delayed/uncertain handover to model the collapse). Gyrth: `successor: "leofwine"`; Leofwine: `successor: null`.
- Alan the Red: `successor` to the second Breton leader (none named in sources).

### 8.2 Units and groups

`UnitGroupSpec` fields used:

| Contingent | `type` (library) | `count` / `men` | `facing` | `formation` | `ranks` | `quality`, `discipline` | `experience` | `motivation` | `rest` | `per_line`, `line_gap` |
|---|---|---|---|---|---|---|---|---|---|---|
| Huscarls | `huscarl` | count 1, men 1,200 | 180 (toward Norman army, south) | `shield_wall` | 7 | library defaults (0.92/0.85) | 0.9 | 0.8 | 0.6 | per_line 150, line_gap 2.0 |
| Select fyrd | `fyrd` | count 1, men 4,000 | 180 | `shield_wall` | 8 | library defaults (0.5/0.3) | 0.3 | 0.4 | 0.4 | per_line 500, line_gap 2.0 |
| Levy / light | `fyrd` | men 800 | 180 | `deep_mass` | 3 | library defaults | 0.1 | 0.3 | 0.4 | — |
| Norman archers | `norman_archer` | count 1, men 1,600 | 0 (toward English) | `archer_block` | 4 | library defaults (0.6/0.6) | 0.5 | 0.3 | 0.7 | — |
| Norman heavy infantry | `norman_infantry` | count 1, men 2,400 | 0 | `deep_mass` | 6 | library defaults (0.62/0.55) | 0.5 | 0.2 | 0.7 | — |
| Norman knights | `norman_knight` | count 1, men 2,000 | 0 | `cav_line` | 2 | library defaults (0.8/0.6) | 0.6 | 0.2 | 0.7 | — |
| Breton knights/infantry | `norman_knight` + `norman_infantry` | men 1,400 | 0 | `cav_line` / `deep_mass` | — | lower discipline (0.5) | 0.4 | 0.1 | 0.6 | — |

Notes:
- `ranks`: huscarl and fyrd wall at 7–8 ranks, derived in §3.2.
- Values for `experience`, `motivation`, `rest` are X unless marked; the sources give only qualitative cues.
- The repo's `norman_archer` shortbow `rof: 6` and `ammo: 40`; `english_longbowman` rof 8 and ammo 72 (in `medieval.json`). These are the Agincourt-side library; no English archers at Hastings.

### 8.3 Orders

`OrderSpec` and `ScriptEntry` used:

- Norman archers: `kind: Attack` with `style: Fire` and `doctrine.fire_range` ~ 200 m (X: uphill penalty via terrain). Use `volleys_then_retire` none.
- Norman infantry: `kind: Attack`, `deploy: Lines`, `lines: 2`.
- Norman knights: `kind: Attack`, `style: Shock`, `discretionary: true`, `pursue: true` only for William's division.
- Feigned flight: `kind: Feint`, `distance` ~ 150 m (X), `pursue: true` on counter-attack.
- English huscarls: `kind: Hold`, `style: Shock` under attack.
- English fyrd: `kind: Hold` with `pursue: true` as a discretionary order triggered by "enemy routing" (Condition `Routed`); this reproduces the fyrd breaking ranks.
- Breton flight: `OrderKind::Withdraw` or simply `Routed` condition on Bretons, with `Routs` checkpoint.

Conditions used in `ScriptEntry.when`: `Routed` (Breton rout), `LeaderLost` (Harold, Gyrth, Leofwine), `After` (time-based feint 12:00), `FatigueAbove` (English front after 14:00).

### 8.4 Doctrine

- Norman side: `attack_style: Fire` for archers; `volleys_before_charge` not used (no Norman FireThenCharge evidence in sources).
- Norman side `pursuit: Limited` for infantry and `Free` only for William's knights during counter-attacks (X).
- English side `pursuit: Free` for fyrd (this produces the breach), `Never` for huscarls (X: sources show huscarls stayed on the crest).

### 8.5 Weather and terrain

- `Weather.ground_wet`: low to moderate (no rain reported at Hastings). Use 0.2 (X; no source reports rain).
- `Weather.wind_speed` and bearing: not in sources; use 2.0 m/s default.
- `Weather.temp_c`: 14 (X; October).
- `Weather.sunrise` `06:48`, `sunset` `16:54` (Lawson pp.212–213).
- Terrain: a ridge of about 700–800 m; slope and marsh as in §3.1. Map through `MapSpec` and `ZoneSpec` for the crest (key: true) and the marsh (X).

### 8.6 Gaps in the schema

- No explicit shield-wall "density" parameter. Use `ranks` plus `per_line`.
- No feigned flight counter. Use two `Feint` orders at 12:00 and 13:30 (X).
- No "rumour of death" event. Model as a morale penalty on the Norman army at 11:00 (X) or skip.
- Harold's death mechanism: `LeaderLost` only. No arrow-to-eye distinction. Fine: the sources disagree, the outcome is robust.

---

## 9. Scholarly disagreements (to carry into the sim)

1. **Breton placement**: WP left, Carmen right [M]. The sim should allow alternate config (repo open question 3).
2. **Breton flight**: real rout (WP, Gesta reading) vs. feigned (some summaries; not the primary narrative) [M]. Use real rout.
3. **Feigned flight existence**: real (WP, Carmen, Gravett) vs. invented after the battle (Licence, Henry of Huntingdon's ditch story) [L]. Keep, mark uncertain.
4. **Forced march**: traditional (Stamford to London to Hastings in ~2 weeks) vs. revisionist (disbanded army, normal ride) (Licence) [L]. Use moderate fatigue.
5. **Harold's death**: arrow vs. knight's blow; William vs. unknown killer (Carmen says William killed Gyrth). Robust outcome.
6. **Army sizes**: English 5,000–13,000; Norman 7,000–12,000 [L]. Use the bands in §2.
7. **Timing**: 09:00 start (WJ third hour) vs. "9am" popular myth; Harold's death "twilight" vs. "late afternoon" [M].

---

## 10. Sources

- William of Poitiers, *Gesta Guillelmi*, ed. and trans. R.H.C. Davis and Marjorie Chibnall (OMT, 1998). Extracts via https://dot-domesday.me.uk/hastings.htm (chapter references II.16–23 quoted from there) and https://penelope.uchicago.edu/~grout/encyclopaedia_romana/Britannia/anglo-saxon/hastings/william.html (excerpt only).
- *Carmen de Hastingae Proelio*, ed. and trans. Frank Barlow (Clarendon, 1999). Translation extracts via https://dot-domesday.me.uk/hastings.htm and https://dot-domesday.me.uk/carmen.htm.
- Anglo-Saxon Chronicle, MS D, via the same dot-domesday extract.
- Wikipedia, "Battle of Hastings" (fetched; cites Lawson, Marren, Gravett, Bennett, Huscroft, Walker, Rex): https://en.wikipedia.org/wiki/Battle_of_Hastings
- Wikipedia, "Gesta Guillelmi" excerpt (uchicago page above is the same passage).
- Lawson, *The Battle of Hastings 1066* (Tempus, 2002). Cited via Wikipedia; not fetched.
- Marren, *1066: The Battles of York, Stamford Bridge and Hastings* (Pen & Sword, 2003). Cited via Wikipedia; not fetched.
- Gravett, *Hastings 1066* (Osprey, 2000). Cited via Wikipedia; not fetched.
- Licence, "Hastings Revisited", The Past: https://the-past.com/feature/hastings-revisited/ (intro only; paid).
- English Heritage, "What happened at the Battle of Hastings": https://www.english-heritage.org.uk/visit/places/1066-battle-of-hastings-abbey-and-battlefield/history-and-stories/what-happened-battle-hastings/ (page body not returned; figures from a secondary search summary, flagged [M]).
- Historic England battlefield report: https://historicengland.org.uk/content/docs/listing/battlefields/hastings (403; not read).
- Morillo, *The Battle of Hastings: Sources and Interpretations* (Boydell, 1996). Not fetched.
- Repo: `docs/research/battles/cannae_hastings.md` Part 2; `crates/sim/data/medieval.json`; `crates/sim/src/scenario.rs`.

## 11. Open items to verify before use

1. Check Davis & Chibnall II.16–23 directly for the Breton wording, feigned-flight count, and English retreat direction.
2. Check Carmen l.337–344, 373–384, 411–444, 478, 557–562 in Barlow's translation.
3. Get Lawson pp.183, 207–213 and Gravett pp.28–34, 64, 72–76 for the cited figures.
4. Confirm the English Heritage front-rank figures (700 yd; ~1,000 men) from the report, not the summary.
5. Confirm the existence and timing of any Norman cavalry action in the marsh. Search returned nothing.
6. Confirm the Breton rout time (10:00–11:00); the source support is secondary only.

---

## 12. Verification pass (realism review, rvM, 2026-11)

William of Poitiers' battle narrative was read in Latin and English (*CfA Bellaria* 34) and the Carmen extracts at dot-domesday.me.uk. Corrections to this file:

1. §4.2 says the Norman volleys "arc over their own infantry because the archers stand behind the front line". WP has the archers and crossbowmen **in front** (*pedites in fronte locavit, sagittis armatos et balistis*), the mailed foot second and the horse last [V]. High-angle shooting belongs to the last phase (WP: *sagittant, feriunt, perfodiunt*; Wace [S]).
2. §4.3: WP says the Breton foot and horse and all the auxiliaries of the left wing gave way, and that "almost every line of the duke's" gave way on the rumour of his death [V]. The Normans in the centre wavered too.
3. §4.3-4.5: the English who left the crest were **pursuers**, "a great part" of the army leaping forward to chase; they were surrounded and destroyed on the slope (WP [V]). No source has the English wall itself rout before the end. The army "did not appear any smaller" after those losses, and it fled only when the day had turned and the king and his brothers were dead (WP [V]).
4. §4.5: WP says the feigned flight was used **twice** [V] ("bis eo dolo simili eventu usi").
5. §4.7: "about twilight" is Florence of Worcester's phrase; the ASC MS D text names the dead without a time [S].
6. §1: Carmen ll.413-420 read: "the French attacked the left, the Bretons the right, the duke with the Normans fought in the centre" [V].
