# When several checks depend on one command

A *witness* is the command whose fighting centre supplies a reference for
another command's position. If that centre disappears, several checks can lose
credit together. A **change in the sign of variant minus base** signals that
the ranking depends on how much weight the shared reference receives.

For two matched evaluations, [the sensitivity check](../../../scripts/analysis/witness_sensitivity.py)
groups scored dispositions by battle, clock and reference command. Each trial
replaces one group with a single check carrying the mean of its grade weights
and the grade-weighted mean of its closeness values. It redistributes the
original disposition points across the resulting checks. Other aspects keep
their contributions. Each trial starts from the original comparison. The
official score stays unchanged.

## Training scenarios

Across the [15 scenario definitions](../../../scenarios), 69 scored dispositions
use command references. Of these, **29 distinct checks form 12 groups** of at
least two. Setup, fixed sectors and legacy position checks are excluded.

| Battle | Clock | Witness | Checks per group |
|---|---|---|---:|
| Cannae | 07:30 | `car_centre` | 3 |
| Cannae | 09:30 | `car_lib_e`, `car_lib_w` separately | 3 |
| Cowpens | 07:55 | `brline` | 2 |
| Hastings | 10:15, 12:00, 15:30 separately | `english` | 3 |
| Leuctra | 13:15 | `spartiates`, `theban_column` separately | 2 |
| Marathon | 08:05 | `persian_centre` | 2 |
| Zama | 08:30 | `rom_hast` | 4 |
| Zama | 09:30 | `car_vets` | 2 |

At Cannae the same three Roman commands must lie between two Libyan wings.
Each wing defines a separate trial over those same three checks. Adding the
two effects would count the same change twice.

## Synthetic Zama reversal

The [Zama notes](../grading/zama.md) cite Polybius 15.14.3–4 and Livy 30.34.11
for [four wing positions relative to the hastati](relative_ancient.md#zama).
Zama allocates 19.5652 points to 12 grade-B dispositions. Suppose a variant
gains 0.10 closeness on each of those four checks and loses 0.25 on
`zd0730_car_vets`. All other observations stay fixed.

| Treatment | Change in battle points |
|---|---:|
| Four separate checks | 19.5652 × (4 × 0.10 − 0.25) / 12 = **+0.245** |
| One group at mean closeness | 19.5652 × (0.10 − 0.25) / 9 = **−0.326** |

These changes are invented for the [regression tests](../../../scripts/analysis/test_witness_sensitivity.py),
which also cover mixed grades, overlapping groups and excluded checks.

## What the check misses

Shared passages can connect different witnesses, clocks and scoring aspects.
At [Leuctra](relative_landmarks.md#leuctra), `lc_d2_column` and
`lc_d2_spartiates` measure different axes using reciprocal references.
`k_column_spartiates` measures first contact. All three draw on
[Xenophon, *Hellenica* 6.4.12–13](../grading/leuctra.md) and the reconstructed
13:15 clock, yet no single trial groups them together. Review the source and
phase before relying on a narrow gain, even when every trial preserves its sign.
