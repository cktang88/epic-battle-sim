# Script `routed` as an event (routed_k 3)

- Symptom: Hydaspes scored 54 with the Indians winning 4 of 4 seeds; in seed 2 no order was given
  after 07:10 and the battle ran to 16:00 untouched.
- Root cause: the main Macedonian attack (07:40 horse archers on the Indian left, 07:50 Alexander and
  Coenus, and everything chained behind them) is written against `routed {ind_son, 0.5}`: "the
  source says the body broke" (compensation_inventory.md 5). The condition was re-read as a state
  when each entry's time came. Porus' son's sortie broke at 07:03 (two bodies broke before the
  Bactrian charge) and rallied by 07:37, so at 07:40 it read false, and never true again.
- Fix (routed_k 3, default): a command's peak beaten share is kept from the start (updated with
  each script pass), and `routed` is met once that peak reaches the share: the rout is an event; a
  later rally does not undo it (Arrian 5.15.2: the son killed, about 400 horse fallen, the chariots
  taken). No new number.
- Gate (local; pod down), against main 485fc76, 15 battles x 4 seeds:
  - A/B +12.4 (thr 40): Hydaspes 54.4 -> 66.7, Waterloo +0.2, all others identical.
    Hydaspes at 8 seeds: 60.2 -> 65.4, winners ind 6 / mac 2 -> 4 / 4.
  - inv 0 in every count; cargo test --workspace passes.
  - Audit: face3 274.4 -> 269.9, rout_thru 0.11 -> 0.05, holes 19.8 -> 19.6, drift_idle 0.01 level.
- Adopted. Remaining at Hydaspes: the Indians still win half the seeds; the next checks are the
  sortie's destruction (k_son) and Alexander's timing on the Indian left (k_alex_left 07:40 vs 08:50).
