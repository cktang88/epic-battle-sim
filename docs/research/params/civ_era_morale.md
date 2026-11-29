# Civilisation and era morale / fighting-style traits: primary-source evidence

Purpose: reusable trait components for the battle simulator. Each row describes a unit's behavioural tendencies, not a battle outcome.

## Grading and method

- [V] = read in the retrieved text during this run (exact wording or close paraphrase; quotes are from the cited translation).
- [S] = secondary or pointer only. Not read in this run; do not use for numeric tuning until checked.
- "not retrieved" = no source text was obtained in this run. Nothing is filled in from memory.

Sources read this run (free, public domain texts):
- Caesar, *Gallic War* (MIT Classics mirror, `classics.mit.edu/Caesar/gallic.mb.txt`, translation as hosted there).
- Polybius, *Histories* Book 2 and Book 18 (Thayer/LacusCurtius, `penelope.uchicago.edu/Thayer/E/Roman/Texts/Polybius/`, Shuckburgh-style translation as hosted there).

Sources attempted but not obtained: Livy 8 and 10 (LacusCurtius paths returned errors), Herodotus 7 (host unreachable), Thucydides 5 (Gutenberg down). Medieval and Napoleonic sources (Bugeaud, Muir) were not fetched.

Caveat: Caesar, Polybius and Livy are Roman-era authors describing other peoples. Their characterisations are evidence of what was reported and believed, not neutral measurements.

---

## 1. Gauls / Celts

**[V] Caesar, *BG* 3.19 (Gauls in general):** "as the temper of the Gauls is impetuous and ready to undertake wars, so their mind is weak, and by no means resolute in enduring calamities." In the same passage, after one reverse, "all the states immediately surrendered themselves."
- Trait reading: high initial elan, low staying power, collective submission after a single defeat.

**[V] Caesar, *BG* Book 4 (chapter not confirmed in this run):** the Gauls are "easily prompted to take up resolutions, and much addicted to change."
- Trait reading: decisions are volatile; allied or morale state can flip quickly.

**[V] Polybius 2.33 (Gaesatae at Telamon, mercenary Gauls specifically):** the naked front rank was exposed to javelin fire. Those who could not reach the enemy "in their impotent rage" rushed in and died, while others "retreating step by step on the ranks of their comrades" threw the rear ranks into disorder. "Thus was the spirit of the Gaesatae broken down by the javelineers."
- Trait reading: strong shock and charge, poor tolerance of sustained missile fire, breakdown into disordered individual rushes, and rear-rank panic that spreads backward.
- Scope: this is one contingent (Gaesatae), not all Celts.

**Not retrieved:** Livy 10.28 (fierce first onset, fading); Caesar on Gallic flank and rear reactions; any rally or pursuit evidence.

| Civ / era | Initial elan | Staying power (hours) | Response to losses | Response to flank/rear | Rally | Pursuit |
|---|---|---|---|---|---|---|
| Gauls / Celts (La Tène, late Republic) | High [V] BG 3.19; Polyb 2.33 | Low [V] BG 3.19, Bk 4 | Collective submission after defeat [V] BG 3.19; disordered rushing and rear-rank panic under fire [V] Polyb 2.33 | not retrieved | Not evidenced; rear ranks spread disorder rather than rallying [V] Polyb 2.33 | not retrieved |

---

## 2. Romans (Republican manipular legion)

**[V] Polybius 18.30–31 (contrast with Macedonian phalanx):** a Roman maniple can meet a phalanx without being pinned to its front; a single Roman faces two pikes in the first rank. The Roman formation is built with intervals, so reserves can respond to flank and rear attacks, and "the enemy's reserve" can strike "the flank and rear of the phalanx."
- Trait reading: formation adaptability and reserve depth, not personal staying power.

**Not retrieved:** Livy 8.8 (line relief, centurion discipline, staying power); any direct statement on Roman morale over hours, losses, or rally.

| Civ / era | Initial elan | Staying power (hours) | Response to losses | Response to flank/rear | Rally | Pursuit |
|---|---|---|---|---|---|---|
| Romans, Republican legion | not retrieved | not retrieved | not retrieved | Adaptable; reserves can respond [V] Polyb 18.30–31 | not retrieved | not retrieved |

---

## 3. Spartan and Theban hoplites

Status: **not retrieved.** Thucydides 5.70 (slow advance to pipes, no pursuit) and the Theban deep column were not obtained in this run. No trait values are proposed for these units until the passage is read.

| Civ / era | Initial elan | Staying power | Response to losses | Response to flank/rear | Rally | Pursuit |
|---|---|---|---|---|---|---|
| Spartans (Classical) | not retrieved (pointer: Thuc 5.70) | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved (pointer: Thuc 5.70) |
| Thebans (Epaminondas) | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved |

---

## 4. Macedonians (Hellenistic phalanx)

**[V] Polybius 18.31:** "nothing can withstand the charge of the phalanx as long as it preserves its characteristic formation and force."

**[V] Polybius 18.31 (brittleness):** when the phalanx "follows up a retreating foe or flies before an attacking foe, they leave behind the other parts of their own army," and the enemy reserve can "appear by a lateral movement on the flank and rear of the phalanx." Polybius concludes the phalanx cannot guard against such opportunities while the enemy can choose the moment to act.
- Trait reading: very high frontal charge value; formation-dependent; poor flank and rear response; pursuit or retreat breaks cohesion.

**Not retrieved:** the explicit rough-ground passage (task pointer: Polybius 18.31). The grep for ground-related terms in Book 18 did not find it, so no rough-ground claim is made here.

| Civ / era | Initial elan | Staying power | Response to losses | Response to flank/rear | Rally | Pursuit |
|---|---|---|---|---|---|---|
| Macedonians, Hellenistic phalanx | High frontal charge [V] Polyb 18.31 | not retrieved | not retrieved | Poor: gaps, flank and rear exposure [V] Polyb 18.31 | not retrieved | Breaks formation [V] Polyb 18.31 |

---

## 5. Persians (Achaemenid)

Status: **not retrieved.** Herodotus 7.223 (levies driven by whips) and the Immortals and archery reliance were not obtained. Herodotus 7 was unreachable in this run.

| Civ / era | Initial elan | Staying power | Response to losses | Response to flank/rear | Rally | Pursuit |
|---|---|---|---|---|---|---|
| Persians (Achaemenid) | not retrieved (pointer: Hdt 7.223) | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved |

---

## 6. Carthaginian mercenary armies

Status: **not retrieved.** Polybius 15.13 was not in the fetched Book 2 or 18 texts. Polybius Book 1 (not fetched in this run) describes the Carthaginian mercenary mutiny, so that is a further pointer.

| Civ / era | Initial elan | Staying power | Response to losses | Response to flank/rear | Rally | Pursuit |
|---|---|---|---|---|---|---|
| Carthaginian mercenaries | not retrieved (pointer: Polyb 15.13) | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved |

---

## 7. Medieval (knights, levies, dismounted men-at-arms)

Status: **not retrieved.** No medieval source was fetched. Knightly honour, ransom and levy behaviour should be sourced before use.

| Civ / era | Initial elan | Staying power | Response to losses | Response to flank/rear | Rally | Pursuit |
|---|---|---|---|---|---|---|
| Medieval knights | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved |
| Medieval levies | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved |

---

## 8. Napoleonic (column, line, square)

Status: **not retrieved.** Bugeaud and Muir were not fetched. The "who broke before contact" question is open.

| Civ / era | Initial elan | Staying power | Response to losses | Response to flank/rear | Rally | Pursuit |
|---|---|---|---|---|---|---|
| Napoleonic French column / line / square | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved | not retrieved |

---

## Supporting references (out of scope, for context)

- [V] Caesar, *BG* 1.52 (Germans): "the Germans, according to their custom, rapidly forming a phalanx," after a sudden rush. Trait: fast onset, then locked formation.
- [V] Caesar, *BG* 1.39 (Germans): the Roman army was seized by a sudden panic. Trait: reputation or appearance can produce shock before contact.

## Open items for the next pass

1. Livy 8.8 and 10.28 (Romans, Gauls).
2. Thucydides 5.70 (Spartans), Thebans.
3. Herodotus 7.223 (Persians).
4. Polybius 15.13 (Carthage) and a clean fetch of 18.31 for rough ground.
5. Medieval and Napoleonic sources (Bugeaud, Muir).
