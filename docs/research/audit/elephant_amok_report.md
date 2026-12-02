# Elephants running amok: the order they cost a body, and the Hydaspes elephant count

Tag ea_. Two items from circ_hydaspes_report.md and circ_zama_report.md.

## 1. The rampage disorder (`eleph_amok_k`, adopted)

### Root cause

`combat.rs rampage_phase` took a flat **0.03 cohesion per second** off every body a rampaging elephant body
touched, friend or foe. The constant had no source. A body touched for 30 s lost 0.9 of its order whatever
its size, depth, formation or drill. Six times the router pass-through rate (0.3/min, movement.rs). A routing
elephant body is also `Act::Rampage` (eleph_open_k), so every beaten elephant body did this to everything it
crossed. At Hydaspes it wrecked whole Macedonian taxeis in seconds (seed 7: Antigenes 2 0.92 -> 0.00 in 21
ticks, Hypaspists 1.00 -> 0.00 in 22 ticks on seed 2). It wrecked the Indian infantry behind the elephants
in the same way.

### Sources: what a maddened beast does to a formed body it runs into

| Source | What it says | Tag |
|---|---|---|
| Arrian 5.17.6 (Chinnock) | "the Macedonians retired whenever they were assailed, for they rushed at the beasts in a more open space"; then they followed and threw javelins as the beasts turned; "the Indians retreating among them were now receiving greater injury from them"; the horse were "cooped up ... in a narrow space around the elephants" | [V] |
| Arrian 3.13.6 (Gaugamela, scythed chariots) | "the men stood apart and opened their ranks, as they had been instructed, in the places where the chariots assaulted them" | [V] |
| Curtius 8.14.16, 23, 26, 30 (Latin, Thayer) | the beast "in suos acrius furit ... in hostem imperio, in suos pavore agitur"; the trumpeting disordered horses, men and ranks; men who pressed the beasts too eagerly were trodden down; worn out by wounds, the beasts "suos impetu sternunt" | [V] |
| Curtius 8.14.28-29 | axes (securis) at the feet and copides at the trunks | [V], not modelled |
| Diodorus 17.88.3-4 (Loeb, Thayer) | the beasts "veered and, no longer manageable, turned upon their own ranks and trampled friendly troops"; Porus' "formations grew more confused" | [V] |
| Polybius 5.84.7-9 (Raphia, Paton, Thayer) | Ptolemy's elephants were "driven back on their own lines"; the guard "gave way under the pressure of the animals"; the peltasts' ranks had been "thrown into confusion by the elephants" | [V] |
| Polybius 15.12.2-4; Livy 30.33.13-16 (Zama) | the beasts passed down the lanes between the maniples; the velites ran back into the lanes | [V] as read for eleph_open_k |

From these sources, a beast breaks the files it runs through, not the whole body. A body is spared when it
lets the beast through its intervals (open order), or when drilled men see it coming and step out of its
path. The bodies that suffer are hemmed in, untrained, taken unawares from behind, or locked in a fight.

### The law (crates/sim/src/combat.rs `amok_disorder`)

For rampaging elephant body i (b beasts) touching body j:

- **Lane share.** f = b x lane / max(W_i, W_j). The lane is the beast's own 3 m breadth, the `elem_w` of
  `elephant_line` (phys.rs occ). At Arrian's plethron interval (5.15.5) f is 0.1, so a beast line crosses
  about a tenth of the files of any body it meets.
- **Rate.** The lane is disordered as the beast runs through j's depth at its run, because rampage moves at
  pace 2 (movement.rs). The rate is f x run / depth per second. Cohesion is multiplied by (1 - lost).
- **Once per lane.** `trampled` (new Element field) stops at f while the beasts stay in contact. Out of
  contact, the lane closes at the body's own re-dressing rate, 0.06 x regen x (0.5 + drill/2) per minute
  (morale.rs).
- **Who is spared.** Two kinds of body lose no order:
  - Open order (`formed_order()` false). Polybius 15.12.4, Livy 30.33.
  - Drilled close order: drill above the ordinary 1.0, the beast on its front, not in melee, and room to
    give 1.5 m (`room_step`). Arrian 5.17.6 and 3.13.6.

  Everyone else has the lane trampled: untrained bodies, bodies taken in flank or rear, bodies locked in a
  fight, and bodies cooped up.
- **Casualties.** The trample casualty term (b x 1.5/min, also unsourced) is unchanged. Its deaths still
  feed the casualty-to-cohesion law (morale.rs 1.2 x losses/men).

An earlier draft spared any close-order body with room behind it. The beasts then passed through the Indian
second line without disorder (aspect Front then Rear: the beast ran through them), which contradicts Arrian
5.17.6 and Diodorus 17.88. A man cannot step back away from a beast at 4.5 m/s. He can only open a lane on a
prepared order (3.13.6). Hence the drill criterion.

### Results

16 seeds per battle, local, base = switch 0, on rebased main 6f430aa (unwilling_k landed). Only elephants
reach `Act::Rampage`, so the other 11 battles cannot change. Cannae seed 1 output is identical except for
wall-clock time.

| battle | base | eleph_amok_k 1 | winners |
|---|---|---|---|
| Hydaspes | 73.8 | 71.3 | mac 16 -> mac 14, ind 2 |
| Zama | 76.8 | 77.9 | rom 16 -> 16 |
| Gaugamela | 81.7 | 81.9 | mac 16 -> 16 (pre-rebase) |
| Cynoscephalae | 74.8 | 74.6 | rom 16 -> 16 (pre-rebase) |
| **sum** | | **-1.4** | threshold at 16 seeds: +-20, not WORSE |

- **Hydaspes checkpoints.**
  - `phalanx_holds` 81% -> 75%. The old drain broke phalanx taxeis that the elephants touched. The phalanx
    breaks that remain come from the melee with the Indian infantry.
  - `ind_breaks` 94% -> 88%.
  - Indian loss p10 73.5% -> 23.5% (the two Indian wins).
- **inv.** 0 with the switch on: Hydaspes, Zama, Gaugamela and Cynoscephalae, seeds 1-4 each.
- **Audit.** Hydaspes, Zama and Gaugamela, seeds 1-2, 300 s snaps. Summed face3 11.1 -> 9.9. No overlap,
  enemy_in, rout_thru or teleport. Drift is at the same level.
- **Tests.** `cargo test -p battlesim --lib` passes.

**Adopted** (default 1) under the round-2 rule: not WORSE, inv 0, audit no worse.

### Masked mechanism (Hydaspes drop)

The old constant did two jobs, and the sources support neither at that size:

- It broke the Macedonian phalanx whenever a beast touched it.
- It collapsed the Indian infantry whenever their own routing elephants ran back through them.

The second job is what won Hydaspes in the bad seeds. With the old law the Indian centre broke at about
09:50 from its own beasts. With the new law each pass costs that infantry about 10% of its order, so in 2
of 16 seeds it fights on and the Macedonian army breaks (seeds 8 and 14).

Arrian's account of the Indian collapse is wider than trampling (5.17.6-7). The infantry was crowded among
the beasts and hemmed in by horse all round, and then the phalanx locked shields and pushed. The sim does not
reproduce that crowding: disposition `hyd_d0900_ind_inf` is the worst checkpoint in both arms. That crowding,
not the beasts' disorder, is the missing mechanism.

### Still open

- Trample casualties: b x 1.5/min is unsourced.
- Axes and copides at the beasts' feet (Curtius 8.14.28-29): no model.
- A beast hemmed in wheels round and sweeps more than its 3 m lane ("in their wheeling and pushing about",
  Arrian 5.17.6). Not modelled: the lane is the beast's breadth.
- The drill > 1 test is binary. A graded share of men who clear the lane would need a source for the shape.

## 2. Hydaspes elephant count (Curtius 8.13.6)

| Source | Figure | Reading |
|---|---|---|
| Curtius 8.13.6, Thayer (Vogel, Teubner 1880) | "CLXXX et V elephantos obiecerat" = 185 | [V] Latin, penelope.uchicago.edu, no apparatus shown |
| Curtius 8.13.6, la.wikisource text | "LXXX et V elephantos obiecerat" = 85 | [V] Latin |
| Gibbon, Decline and Fall ch. 1 note, citing Q. Curtius viii.13 | "eighty-five elephants" | [V] |
| Arrian 5.15.4 | about 200 | [V] per grading/hydaspes.md; not re-fetched (Wikisource rate limit) |
| Diodorus 17.87.2 (Loeb, Thayer) | "one hundred and thirty elephants" | [V] |

The common text and Gibbon read 85. Only Thayer's Vogel transcription prints 185, as a variant or a
transcription slip. I could not see Vogel's apparatus, so the variant is recorded, not resolved.

The conduct doc's rule (conduct/hydaspes.md section 1: "Arrian's totals are the working figure, with
Diodorus as the low band") puts the count at 130-200. At Arrian's own plethron interval that is a 4.0-6.1 km
elephant front. With the wing infantry (2 x 330 m) and the horse and chariots beyond them (2 x 650 m), it does
not fit between the river (x ~400) and the map's east edge (7,400 m). The scenario's 85 beasts span 2.55 km.

I did not move the value. Changing it would mean redrawing the whole Indian deployment and every position
anchored to it, which is a geometry decision, not a count. The scenario now records the departure
explicitly:

- **Unit note.** A new `note` on `ind_eleph`'s unit gives the readings and the rule, and says the departure
  is forced by the frame, not chosen for the score. The beast count enters no loss check.
- **Disposition desc.** `hyd_d0700_ind_eleph` now tags Curtius and Diodorus [V] with the variant.
- **Conduct doc.** conduct/hydaspes.md: the source table, the strength section and the brief comparison
  now carry the verified readings and the departure.

No score effect: the change is text only.

**Remains:** widening the map, or reconsidering the deployment, so that the rule's 130-200 beasts can stand
at a plethron.
