# Where the tokens went on 2026-12-09, and how to spend them better

The weekly usage limit was hit at about 13:40 UTC on 2026-12-09, roughly eight hours after six cloud sessions and up
to four local agents started on the build-it-right program. Every worker stopped mid-task. This note measures where
the tokens went (from each worker's own transcript or result record) and sets the rules that follow from it.

## Measured usage (2026-12-09, 05:40-13:45 UTC)

| Worker | Model calls | Cache reads | Mean context per call | Output | List cost (where reported) |
|---|---|---|---|---|---|
| S4 Cannae (cloud) | ~600 | 207 M | ~350 k | 301 k | $53.3 |
| S1 fudges (cloud) | ~400 | 123 M | ~300 k | 245 k | $36.4 |
| S2 Hastings (cloud, stopped 09:47) | - | ~29 M | - | 59 k | $9.3 |
| S5 Cowpens (cloud, stopped 06:39) | - | ~16 M | - | 53 k | $6.9 |
| C3 morale (local agent) | 540 | 179 M | 332 k | 370 k | - |
| C6 fire / dead switches (local) | 527 | 155 M | 296 k | 327 k | - |
| C5 movement (local) | 440 | 109 M | 249 k | 272 k | - |
| C2 Hastings (local) | 382 | 95 M | 252 k | 233 k | - |
| Patch porting (local) | 168 | 22 M | 133 k | 73 k | - |
| Coordinator (this session) | 330 | 107 M | ~320 k | 175 k | - |
| **Total** | **~3,400** | **~1,050 M** | | **~2.1 M** | roughly $280 |

S3 and S6 are not in the table: their first workstreams were short. The costs are the sessions' own reports at
list price, given as a scale.

## What the numbers say

1. **About 85% of the spend is cache reads, and cache reads are (number of model calls) × (context size).** No
   worker wrote much: 2.1 M output tokens in total. The bill came from re-reading 250-350 k token contexts on every
   one of ~3,400 calls.
2. **Contexts were never reset.** Every worker ran one long conversation. Each new item (switch, trace, handoff)
   was added on top of everything before it, so by mid-morning every call re-read a few hundred thousand tokens of
   history unrelated to the item at hand.
3. **Most calls were not thinking, they were waiting.** Workers launched a 15-battle smoke run in the background,
   then checked on it, read partial output, checked again ("waiting on the three 2-seed smokes…").
   - With four local agents on a 4-core machine, the load reached 30-70. A 2-seed smoke check took 20-40 min
     instead of about 5, and two queues hit the 2-hour kill.
   - Each extra minute of waiting turned into more full-context calls.
4. **Coordination multiplied it.**
   - The coordinator checked in every 25 minutes and read large session-record blobs (`list_events` returns pages of
     internal metadata).
   - It relayed findings between workers. Every relayed message woke a worker, which costs one full-context read
     of 300-500 k tokens.
   - Three cloud sessions stopped for hours to ask the user to confirm a rule change sent to them mid-stream. The
     coordinator then started four local agents to cover their lists on a machine with too few cores for them.
5. **Rework.**
   - Some work was abandoned part-way:
     - a 38-variant forward screen stopped at 9;
     - a 4-hour gate run under the old rule, finished after the rule had changed;
     - 8-seed re-measurements after the 2-4-seed rule was set.
   - Some flips were reverted or bisected after landing: line_face_k/line_charge_k, the countermarch attempt, and the
     lattice-test bisect.
   - Some of that is the honest cost of the new rule. Most of it came from running too many changes at once on
     shared main.

## Rules from here (added to WORKFLOW.md)

1. **One item per worker, fresh context.**
   - A worker gets one switch, one fudge or one bug, with a self-contained brief, and ends when it is pushed.
   - The next item goes to a new worker, not the same conversation.
   - Target: under ~100 k tokens of context, under ~80 calls per item.
2. **No polling.**
   - Run a sim in the foreground when it takes a few minutes. Otherwise run it in the background and do nothing
     until its completion notice arrives.
   - Never check a running job's partial output.
   - Batch the variants of one question into one run.
3. **Match workers to cores.**
   - At most one sim-running agent per 4-core machine. Parallel work goes to separate cloud VMs, each with its own
     CPU.
   - At most three workers at once, so main does not churn under the others.
4. **Cheaper models for mechanical work.** Use the default model for diagnosis. Use a smaller model for deleting code,
   running a smoke check and reporting numbers, bisecting, or doc updates.
5. **Lean coordination.**
   - Check in hourly, by `git log` and a status line each worker writes in WORKSTREAMS.md. No reading of session
     transcripts.
   - Relay to a running worker only what blocks it.
   - Give each new worker the current rules in its first brief, so it never needs a confirmation round.
6. **Measure in batches.** Run the fidelity tracker after a batch of flips lands, not after each one.
7. **Make the sim cheaper to run.** A 2-seed smoke check of all 15 battles is the unit of almost every decision.
   Halving its wall time halves the waiting calls. Profile it (`BSIM_PROF=1`) and take the top entries before the
   next big batch of switch work.

## Smoke-check speed (2026-12-11)

`battlesim eval scenarios/*.json --runs 2`, 4-core cloud VM, release build. The `--json` output is byte-identical
(`cmp`) after every change, and `cargo test --release` passes.

| step | wall | user CPU |
|---|---|---|
| before | 4m10s | 15m16s |
| battles run longest first | 4m07s | 16m12s |
| + perceive: screen test skips bodies the sight line misses | 4m06s | 16m08s |
| + lattice: contact-pair constants once a tick | (not timed alone) | |
| + perceive: compact list of possible screens | **3m52s** | 15m12s |

That is about 7% faster, not the 2x asked for. On this VM the same build varies by about 5% from run to run, so the
rows before the last are within noise. The per-phase numbers below are the reliable measure.

**Per phase, zama seed 1, one thread** (`RAYON_NUM_THREADS=1 BSIM_PROF=1 battlesim run scenarios/zama.json --seed 1`;
repeat runs agree to about 1%): perceive 11.39 s → 9.03 s, lattice 10.87 s → 10.35 s, all phases 42.8 s → 39.8 s.

**Where the time goes now.** Full-suite profile, self time: lattice_step 17%, cell_resolve 9% (called by displace and
clear_step_in), perceive 7% (24% on zama alone), morale_phase 7%, resolve_friend_overlaps 4%, front_threat 2%. Waterloo
(~100 s a run), Austerlitz (~87 s) and Cannae (~60-77 s) are 45% of the CPU. No single function is a clear 2x. The
sections of lattice_step are each 1-3 s out of zama's 41 s.

**Notes for the next attempt:**
- `BSIM_PROF=1` prints an empty table under `eval`, because the timers are thread-local and the runs are on pool
  threads. Use `battlesim run` on one battle with `RAYON_NUM_THREADS=1` (steady to about 1%), or the pprof flamegraph
  (`--features prof`, `BSIM_PPROF=out.svg`).
- pprof drops libc frames, so malloc and free show up as the caller's self time. A faster allocator such as mimalloc
  could be worth trying: it adds a dependency and does not change results. It was not tried; adding the dependency
  needs approval.
- cell_resolve: each cell is tested against every friend cell in the body's bounding box, every sweep, for up to
  3 move scales. An exact prefilter has to allow for the cell moving within its own loop. A conservative margin
  with a fallback to the full scan would work.
- Not done: profile-guided optimisation, and `target-cpu` flags (they would make the binary less portable to the pod).
