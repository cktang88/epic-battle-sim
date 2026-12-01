# Scoring report: contact aspect (build A)

## What
- New checkpoint kind `engagement` (aspect `contact`, default battle weight 3): who fought whom, and when.
  `a`, `b`: a command or list of commands per side (subordinates included); `state`: `engaged` through
  [`from`, `to`], `not_engaged` through a window, or `first_contact` at `at`; `sd` in minutes; `mode` melee
  (default) / missile / any; `on` flank / rear / flank_or_rear (the face of `b` struck).
- Engine log (`crates/sim/src/fidelity.rs`, read only by evaluation): every tick, each pair of leaf commands
  whose bodies touch (the engine's contact list, fugitives being cut down included) or hit each other with
  fire or artillery (`combat::apply_hit`), per history minute, with the faces struck, the first contact time
  in the minute and the contact width.
- Scoring: z = timing miss / sd, closeness exp(-z^2/2) (no pass bonus). `first_contact`: |first - at|; never in
  contact: the time left to the end, at least 3 sd. `engaged`: the minutes of the window without contact (a
  window matched over a share m of its length L misses by (1-m)L, the equivalent timing shift); no contact
  in the window: L plus the distance to the nearest contact. `not_engaged`: the minutes in contact. A pair
  touching within the last 3 minutes is still engaged (the engine's lull is 90 s).
- `CheckResult` carries `measured` (what the run did, in words), `z` per component (dispositions: pos,
  facing, front, depth, spread) and the commands named, for the breakdown (build C).
- 125 keyframes in the 15 battles (6-10 each), from the sourced research; derivations in each
  `docs/research/grading/<battle>.md`, section "Contact keyframes".

## Numbers (pod, seeds 1-4, 15 real battles)
Suite mean fidelity 78.6 before, 76.0 after (contact aspect mean closeness 66.6). Per battle:

| battle | before | after |
|---|---|---|
| agincourt | 85.3 | 83.4 |
| austerlitz | 90.1 | 82.1 |
| cannae | 83.6 | 77.0 |
| cowpens | 85.1 | 80.6 |
| cynoscephalae | 71.2 | 72.5 |
| gaugamela | 86.2 | 81.0 |
| hastings | 64.6 | 64.3 |
| hydaspes | 69.5 | 66.6 |
| leuctra | 67.6 | 68.5 |
| marathon | 77.5 | 78.8 |
| pharsalus | 84.5 | 78.9 |
| pydna | 91.0 | 91.7 |
| thermopylae | 70.3 | 72.4 |
| waterloo | 72.6 | 70.1 |
| zama | 80.0 | 72.4 |

The sim itself is unchanged: every existing checkpoint value is bit-identical (checked on Cannae, 2 seeds).
Eval CPU time: within 1% (Zama 17.9 s vs 18.0 s, Hastings 8.6 vs 8.5, 4 runs).
