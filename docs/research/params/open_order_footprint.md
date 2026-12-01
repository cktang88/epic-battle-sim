# Occupied ground of open-order bodies: beasts, chariots and loose men

Research date: 2026-12-01. Scope: the ground one element of an open-order body stands on (formation
fields `elem_w`, `elem_d` in crates/sim/data/common.json; phys.rs `occ`), and what the sources say
about friends passing through the intervals of a spaced line. Used by `occ_k` (tuning.rs) and by the
physical invariants and realism audit (open_order_report.md).

Confidence key, as in formations_spacing.md: **High** = primary text checked; **Medium** = one reliable
secondary source, or a primary passage known through translation and not re-read this session;
**Low** = an estimate from general knowledge or from the model's own sourced numbers. No web search
was available in this session, so the passages below were not re-read; their confidence is at most
Medium.

## 1. What is occupied and what is interval

An open-order body (an elephant line, a line of chariots, skirmishers, loose horse) is drawn by the
engine as one rectangle: files of `file_w` m by ranks of `rank_d` m. Only part of each file-by-rank
cell holds a beast, a car or a man; the rest is interval:

- **Elephant intervals.** Porus posted his elephants in front of his foot "not less than a plethron"
  (about 30 m) apart (Arrian, Anabasis 5.15.5). This is the elephant_line's file_w of 30 m.
  Confidence: **Medium**.
- **Friends in the intervals.** The foot stood behind the beasts, with bodies reaching into the
  intervals between them (Arrian 5.15.6-7). Light troops stood with the elephants (Diodorus 19.83.2,
  Gaza). Confidence: **Medium** (Arrian), **Low** (Diodorus, not re-read).
- **Beasts driven through a friend's intervals.** At Zama Scipio drew his maniples up one behind
  another, leaving lanes, and filled the intervals with velites (Polybius 15.9.7-10; Livy
  30.33.1-3). The elephants that reached the Roman line were driven down the lanes and passed through
  without harm to the Romans (Polybius 15.12.3-4; classical_melee_passages.md). Confidence: **Medium**.
- **Chariots through a friend's intervals.** At Gaugamela the Macedonian ranks parted where the
  chariots came and let them through (Arrian 3.13.6). Confidence: **Medium**.

So the interval is ground that friends pass through, in both directions. The beast, the car and the
man are not.

## 2. Element sizes

| Formation | elem_w x elem_d (m) | In a cell of (m) | Basis | Confidence |
|---|---|---|---|---|
| elephant_line | 3 x 6 | 30 x 8 | An Asian elephant is 5.5-6.4 m from trunk base to tail and about 2.5-3 m at the shoulder (Shoshani and Eisenberg, Mammalian Species 182, 1982, recalled). Its body is about 1.5-2 m broad; with the tower and crew, the mahout's goad and the men at its flanks, 3 m. The African forest elephants of Raphia and Zama were smaller than the Indian (Polybius 5.84.5-6), so 3 x 6 m is the larger beast | Low-Medium |
| chariot_line | 3 x 5 | 6 x 8 | The Indian chariot had four horses abreast and six men (Curtius 8.14.3-4); the scythed chariot also had four horses (Xenophon, Cyropaedia 6.1.29-30). Four horses abreast at 0.75 m a horse (a harnessed horse's breadth: the model's ridden horse knee to knee is 1.0 m, cav_line file_w) give 3 m. A horse's length of 2.5-3 m (cav_line rank_d 3 m) plus pole and car give 5 m. Littauer and Crouwel (1979) has measured cars; not read | Low |
| skirmish, open_order | 0.9 x 1.0 | 3 x 4; 1.5 x 1.2 | A man with his arms occupies three feet in breadth in close order (Polybius 18.29.2, 18.30.6; formations_spacing.md), and the model's close-order rank is 1.0 m (hoplite_phalanx rank_d) | High (breadth), Medium (depth) |
| cav_loose | 1.0 x 3.0 | 2.5 x 4 | A ridden horse knee to knee in the model's close order (cav_line file_w 1.0 m, rank_d 3.0 m; horses.md) | Medium |

## 3. Loose men do not stand as a lattice

Skirmishers and loose horse do not keep their places in their files the way beasts and cars do.
A skirmisher stands in a 3 x 4 m cell on 0.9 x 1.0 m of his own ground, about 8% of it. When a
close-order friend stands in or moves through the body's outline, its men stand on the ground left
free, as the velites stood in the intervals of the maniples (Livy 30.33.3). The model counts a loose
body of men as standing on a close-order friend only when that free ground is too small for its men
at their own breadth (phys.rs `loose_crowded`):

  footprint area - (area shared with close-order friends) < men x elem_w x elem_d.

The invariants and the audit count it when the shortfall is more than a 0.25 m strip round the
footprint (0.25 x its perimeter), the allowance they give two close-order rectangles; the body steps
to room as soon as it is short at all.

A loose body is not counted against another open-order body. Loose men close into their own
intervals, three times their breadth, to let a man, a horse or a beast through (Polybius 15.12.4).

## Unresolved

- The elephant's breadth with its tower and escort (3 m) is an estimate. A published measurement of
  the breadth of a war elephant with its howdah would replace it.
- Chariot car dimensions (Littauer and Crouwel 1979; Anderson, Ancient Greek Horsemanship) were not
  read.
- The size of the escort of foot each elephant had is not modelled as occupied ground. The escort
  stood in the intervals and gave way like any loose men (section 3).
