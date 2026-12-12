# Did the events happen in the recorded order?

A source can establish sequence even when clock times are uncertain. **Event order**
compares one cited pair per training battle within each replay. It awards
**no extra fidelity points**.

## Run the report

Run from the repository root.

```sh
./target/release/battlesim eval scenarios/*.json --runs 4 --seed0 0 --json > eval.json
python3 scripts/analysis/fidelity_report.py eval.json --real-only > report.md
```

Add `--vs baseline.json` to compare matching battles, scoring versions, checkpoints
and seeds. Gains and losses count seeds entering or leaving **ordered**. Check for
missing events or ambiguity before interpreting a loss as a reversal.

| Result | Interpretation |
|---|---|
| Ordered | The first event's latest possible time precedes the second's earliest. |
| Reversed | The opposite order holds. |
| Unresolved | The events tie or their time ranges overlap, including a shared endpoint. |
| Missing | An event was absent in this replay, recorded as a `null` array entry. |
| Dashes | A checkpoint or its entire time array is unavailable. Separate medians cannot establish a sequence. |

The engine samples a command's rout fraction by the minute. A threshold first observed
at elapsed second `t` gets the interval `[max(0, t − 60), t]`. Other events use
their recorded simulation times.

## Read the evidence

- [Ancient battles](order_ancient.json) — Polybius 3.115.1–3 places the light troops
  before the cavalry clash at [Cannae](../grading/cannae.md). Their first encounter
  can be a missile hit or melee. The account gives no interval.
- [Landmark engagements](order_landmarks.json) — Xenophon, *Hellenica* 6.4.10–13, places the
  cavalry fight before the infantry clash at [Leuctra](../grading/leuctra.md).
- [Macedonian battles](order_macedonian.json) — At [Cynoscephalae](../../../scenarios/cynoscephalae.json),
  the Roman right's attack order already requires the left to be engaged. Agreement
  partly reflects that scripted prerequisite and offers limited independent corroboration.
- [Medieval battles and Cowpens](order_medieval.json) — At [Hastings](../grading/hastings.md),
  the first recorded missile hit between the named groups stands in for opening fire.
  It can come from either side and can lag the first shot.

## Follow the timestamps

[`World::engagement_observation`](../../../crates/sim/src/fidelity.rs) returns the first
matching tick. The report accepts only unwindowed `first_contact` engagements.
[`World::evaluate`](../../../crates/sim/src/sim.rs) stores elapsed seconds in
`CheckResult.event_s`. The [CLI](../../../crates/cli/src/main.rs) preserves seed order
in `event_times_s`. [The report](../../../scripts/analysis/fidelity_report.py) merges
disjoint chunks before [classifying pairs](../../../scripts/analysis/phase_order.py).

Tests cover [contact timing](../../../crates/sim/tests/engagement_clock.rs),
[missing entries in CLI output](../../../crates/cli/tests/snapshot_history.rs) and
[pairing, uncertainty and claim IDs](../../../scripts/analysis/test_phase_order.py).
