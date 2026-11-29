# Grading brief: Battle of Hastings (14 October 1066)

Scenario: `/home/user/epic-battle-sim/scenarios/hastings.json`
Conduct source: `/home/user/epic-battle-sim/docs/research/conduct/hastings.md` (cited below as "conduct §x")

Confidence tags follow the conduct doc: [H] high, [M] medium, [L] low or contested, [X] inference or assumption.

**Source-access caveat.** I did not re-read the primary texts in this pass. Citations to Gesta II.16–23, Carmen line numbers and ASC wording are taken from the conduct doc's own extracts. I ran two web searches (budget 5, two used). They did not confirm the Breton-flight-at-twilight timing, the "unhorsed three times" claim, or Marren's casualty table. Those points are marked as unverified below.

---

## 1. Aims of each side

### 1.1 Harold (English)

- **Aim:** hold the ridge at Senlac and stop the Norman army from getting past the crest. The sim's "block" framing is consistent with this.
  - William of Poitiers (Gesta II.16–17) places the English "on the hill" in a wall, and Norman attacks are shown failing to dislodge them (conduct §4.2) [M].
  - Carmen l.373–384 has the English dismount and leave horses to the rear, which signals a planned static defence (conduct §1, §3.2) [M].
  - Anglo-Saxon Chronicle: the King and both brothers fell in the battle (conduct §1, §4.6) [H on deaths; the "defend the ridge" aim itself is inference, X].
- **Willingness to pay:** high. He kept the wall through the morning and early afternoon while losing men, and he fought on after his brothers were killed (conduct §4.6, §5.3). Marren is cited (via secondary summaries only) as arguing that the early deaths of Gyrth and Leofwine may have pushed Harold to keep fighting (conduct §4.6) [L].
- **Not attested:** any Harold decision after the wall held (conduct §5.3: "no conduct decisions attested after the wall held"). The sim should not assume a planned counter-stroke or retreat plan.

### 1.2 William (Norman)

- **Aim:** force a decision. A siege or long wait was not the goal; he needed to break the shield wall. WP (Gesta II.16–18) presents the Norman plan as an open battle with archers first, then infantry, then knights (conduct §2.2, §4.2) [M].
- **Willingness to pay:** high. He committed the Breton division early and it broke (conduct §4.3). He used feigned flights, which ran the risk of losing the initiative to the English (conduct §4.5). He also accepted heavy losses in repeated knight charges, which the sources say "failed to break the shield wall" (conduct §2.2, table) [M].
- **Political frame (for the sim's leader model, not a battle aim):** WP and the Carmen both frame the campaign as a claim to the English throne. Harold's oath and the papal banner are the usual citations (conduct §2.2, Eustace's banner) [M]. The conduct doc does not cite a primary passage stating William's battle aim in those terms, so treat this as context only [X].

### 1.3 Net for grading

Harold's aim is defensive and fixed to the crest. William's aim is offensive and needs a decision. The sim should grade the English on whether the crest is held and how it falls, and grade the Normans on whether they break the wall, not on casualty exchanges alone.

---

## 2. Recommended aspect weights

Scale: 0 = not graded, 1 = light check, 2 = important, 3 = primary.

| Aspect | Weight | Justification |
|---|---|---|
| objective | **3** | The outcome is the best-attested fact in the whole battle. The Normans won and the English army was destroyed (ASC, WP, Carmen; conduct §6.3) [H]. The sim should rate this above all else. |
| position | **2** | The English holding the crest is attested by several sources (conduct §3.2, §4.2). The exact coordinates are not. Grade the crest-held and "English stay on the ridge all day" pattern. Do not grade the pursuit's exact path (no source gives one). |
| event | **2** | The key events are attested in outline: Breton flight, pursuit, feigned flights, Harold's death. Their timing is weak. Breton flight: "about an hour", dating [L] (conduct §4.3). Feigned flight count: 2 from WP, but Licence disputes it [L] (conduct §9.3). Harold's death: "about twilight" from ASC MS D / Florence of Worcester [M]. Weight 2, not 3, because the sequence and times are soft. |
| losses | **1** | Totals are secondary-only. Marren (via Wikipedia summary) gives about 2,000 Norman and about 4,000 English dead (conduct §6.2) [L]. Web searches gave matching or near-matching figures from Wikipedia mirrors and New World Encyclopedia, with the infobox showing 3,000 and 5,000 [L]. Norman strength itself is [L] (7,000–12,000). Losses are a band check, not a precise target, so weight 1. |
| leaders | **2** | The deaths of Harold, Gyrth and Leofwine are attested (ASC; Bayeux Tapestry label) [H]. William surviving is attested [H]. The timing and the cause of Harold's death are contested [L] (conduct §4.7). Weight 2 for the deaths, and the William-survives check is cheap to keep. |

**Timing note (required).** The battle lasted about 09:00 to dusk, so about eight hours of fighting. The English collapse is the sim's most important timing check. Harold's death at twilight (about 16:30–18:00 per conduct §4.7; sunset 16:54) is the decisive event. The collapse of the army should follow within about 30 minutes of that death (conduct §5.4, item 5). The scenario's window for Harold's death is 15:30–17:45 (checkpoint `harold_killed`). The conduct doc's window is 16:30–18:00 (CP-H8). The two windows disagree at the start, and the scenario's window is wider. Keep the scenario window but align the English-collapse timing check with Harold's death, not with a fixed clock time.

**Source-confidence note.** The English collapse depends on leader death and not on attrition alone (conduct §5.3). The scenario's `en_wall_holds_10` and `en_loss_15` checkpoints should therefore be read as attrition checks, not collapse checks.

---

## 3. Position checkpoints

**Frame used.** Sim coordinates are metres (2000×1500 map, cell 10). The English crest is at y=500 (ridge geometry, `heights[0].pts`). Y increases toward the Norman side, so the English retreat bearing 0 (north) is toward decreasing y. This matches `sides[].retreat_bearing` (en 0, nm 180) and the `facing` values (English 180, Normans 0).

**Derivation.** The English sub-line x ranges come from the OOB:
- gyrth: 678–945 (centre 811)
- royal: 945–1058 (centre 1001)
- leofwine: 1058–1325 (centre 1191)

The total English frontage is 647 m. This matches the conduct doc's "about 700 yd / ~640 m" (conduct §3.2) [M]. So the scenario's x-spacing is consistent with the sources.

Norman archers are at y=880 (scenario deployment). No source gives a distance from the crest, so that position is [X].

```json
[
  {"id": "en_crest_gyrth_0930", "grade": "B", "kind": "position", "command": "gyrth", "at": "09:30", "pos": [811, 500], "tol": 80, "desc": "West wing (Gyrth) on the Senlac crest at the start of the fight. Sources: WP Gesta II.16 and Carmen (English hold the hill in a wall); conduct §3.2 (frontage ~640 m). Derivation: centre of the gyrth sub-line (678-945) on the ridge line y=500. Position is a scenario-derived midpoint, not a source coordinate."},
  {"id": "en_crest_royal_0930", "grade": "B", "kind": "position", "command": "royal", "at": "09:30", "pos": [1001, 498], "tol": 60, "desc": "Harold's housecarls on the crest by the royal standard at the start of the fight. Sources: conduct §4.7 and §5.3 (Harold on the crest; died at his position); ASC. Derivation: centre of the royal sub-line (945-1058) at the crest. The x-centre is a scenario-derived midpoint; the source places Harold near the standard on the crest, not at a given x."},
  {"id": "en_crest_leofwine_0930", "grade": "B", "kind": "position", "command": "leofwine", "at": "09:30", "pos": [1191, 500], "tol": 80, "desc": "East wing (Leofwine) on the Senlac crest at the start of the fight. Sources: as for gyrth (WP Gesta II.16; Carmen; conduct §3.2). Derivation: centre of the leofwine sub-line (1058-1325) on the ridge line. Scenario-derived midpoint."},
  {"id": "nor_arch_open_0900", "grade": "C", "kind": "position", "command": "nor_arch", "at": "09:00", "pos": [1000, 880], "tol": 120, "desc": "Norman archers in front of the infantry, opening fire up the slope at the start of the archery phase. Sources: Carmen l.337-344 ('to open the battle with arrows'); Gesta II.16 (archers in front). Derivation: the order (archers ahead, infantry behind) is attested; the distance from the crest is not. y=880 is the scenario deployment line (about 380 m from the crest). Grade C because the distance is inference."},
  {"id": "en_crest_royal_1530", "grade": "B", "kind": "position", "command": "royal", "at": "15:30", "pos": [1001, 498], "tol": 100, "desc": "Harold still on the crest at the royal standard, before his death. Sources: conduct §4.7 (Harold died on the crest, 'about twilight', ASC MS D / Florence); Bayeux Tapestry death scene at the standard (conduct §1). The sources place him on the crest until his death. Derivation: same x-centre as the 09:30 checkpoint. The tolerance is wider because the source gives no exact position."}
]
```

**What is not checkpointed, and why.**
- The English pursuit down the slope (Breton flight, ~10:00–11:00): the sources say the English ran down the slope but give no coordinates (conduct §4.3). Not graded as a position.
- Breton division position during the flight: WP and the Carmen disagree on the side (left vs right, conduct §2.2, §9.1). Not graded as a position.
- Feigned-flight start points: the scenario gives a 220 m feint distance, which is [X] (conduct §8.3 gives 150 m). Not graded as a position.
- William's position at the rally (~11:00): no coordinates in the sources. Not graded.

---

## 4. Prisoner and killed checks

- **Prisoners:** no source gives a prisoner count. Do not add a prisoner check.
- **Killed by side:** only totals as bands, no per-command or per-leader split. The ASC names the English leaders killed (Harold, Gyrth, Leofwine). The Carmen claims William killed Gyrth (l.478, partisan claim, conduct §4.6). This is not a per-leader loss figure.
- **Totals to use:** Norman about 2,000 dead and English about 4,000 dead, from Marren as summarised in secondary sources [L]. This supports the scenario's bands (`nm_losses` 10–30% and `en_losses` 40–85%) but does not confirm them. The scenario's `nm_losses` text cites "about 2,000 of ~7,500". The conduct doc uses a 8,000–10,000 Norman working band (conduct §2.2). The scenario's ~7,500 Norman base is not the conduct doc's working figure. Reconcile before grading the Norman percentage.
- **Unverified:** the scenario's `william_lives` note says "unhorsed three times". Neither the conduct doc nor my two searches confirmed this. WP is cited for the duke being unhorsed (conduct §1, §4.4). Keep the William-survives check; drop the "three times" detail from the desc unless it is checked.

---

## 5. Ready-to-paste grading

```json
{"grading": {"objective": 3, "position": 2, "event": 2, "losses": 1, "leaders": 2, "note": "Norman victory and English army destruction are the best-attested facts; the English crest position and the Harold-death timing are secondary-sourced; casualty totals are secondary-only bands, so losses are a light check."}}
```

---

## 6. Discrepancies to resolve in the scenario (not changed here)

1. `harold_killed` window 15:30–17:45 (scenario) vs. 16:30–18:00 (conduct CP-H8). Align or document.
2. `gyrth_killed` and `leofwine_killed` window 13:00–17:30 (scenario) vs. 16:00–16:30 ±45 min (conduct CP-H7). The conduct doc itself says the brothers fell during an afternoon pursuit or near Harold, and the timing is contested [L].
3. Norman base ~7,500 (scenario `nm_losses` text) vs. 8,000–10,000 working band (conduct §2.2).
4. `william_lives` desc "unhorsed three times": unverified.
5. Breton side: scenario deploys Bretons on the west (Norman left), which matches WP. The Carmen says right. Keep WP and note the conflict.
6. Scenario `en_wall_holds_10` (losses ≤ 0.12 at 10:00) and conduct CP-H2 (≤ 10%): no source gives a number. Keep as qualitative.

---

## 7. Sources cited

- William of Poitiers, *Gesta Guillelmi* II.16–23 (Davis & Chibnall, OMT 1998). Extracts via conduct §10 and https://penelope.uchicago.edu/~grout/encyclopaedia_romana/Britannia/anglo-saxon/hastings/william.html. Primary text not read directly in this pass.
- *Carmen de Hastingae Proelio* (Barlow, 1999), line numbers as cited in conduct §1.
- Anglo-Saxon Chronicle, MS D, and Florence of Worcester (for "about twilight"), as cited in conduct §1, §4.7.
- Bayeux Tapestry, as cited in conduct §1 (pictorial, restoration disputed).
- Marren, *1066* (2003), Lawson (2002), Gravett (2000): secondary summaries only, as in conduct §10.
- Licence, "Hastings Revisited", The Past (intro only).
- Web search (2 of 5): results were mostly Wikipedia mirrors and encyclopaedias. They gave casualty ranges (about 2,000 Norman / 4,000 English; infobox 3,000 / 5,000) and did not confirm the Breton-twilight timing, the "unhorsed three times" claim, or Marren's exact table.
