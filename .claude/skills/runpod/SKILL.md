---
name: runpod
description: Run heavy battle-sim jobs (full-suite evals, ablations, profiling) on the RunPod pod in the background via its web terminal. Use when a suite or many seeds would take minutes locally, or the user asks to use the pod.
---

# RunPod for heavy sim jobs

Read `scripts/runpod/README.md` first. Summary:

1. **Secrets stay out of the repo.** `RUNPOD_TERM_URL` (web-terminal URL with a secret path) and any
   RunPod API key come from the user. Store them in your scratch dir (mode 600) or an env var. Never
   write them to tracked files, commits, PRs or logs you publish.
2. **Check the pod is up:**
   ```
   SSL_CERT_FILE=<ca bundle if needed> scripts/runpod/pod.py 'nproc; uptime'
   ```
   If cargo is missing (the pod restarted), run `bash /workspace/bootstrap.sh`.
3. **Push HEAD**, then queue jobs; `podsuite.sh` returns at once:
   ```
   scripts/runpod/podsuite.sh <label> 6 ['BSIM_TUNE={...}'] ['scenario glob']
   ```
   The pod's worker runs them back to back at full parallelism. **Never leave the pod idle**: queue
   the baseline and all the variants you will want, plus seed or held-out sweeps, before you start
   local work. Check with `scripts/runpod/podq.sh  (cancel outdated pending jobs: scripts/runpod/podcancel.sh <label>...)`.
4. **Never wait on the pod** (no sleep-polling). Keep implementing or tracing locally, and read
   results with `scripts/runpod/podget.sh <base> <variant>` when you next need them. Judge by
   paired per-battle deltas over the real battles (micro tests separately).
   **Use 24 runs for decisions.** Several battles are bimodal: the outcome flips by seed. The same
   engine at 6 vs 12 runs differed by -13 (Pharsalus), -11 (Hydaspes) and +6 (Leuctra). Disk is cleaned automatically by the worker when the root disk is
   over 80%.
5. **Profiling:**
   - `BSIM_PROF=1` gives the phase table.
   - `--features prof` with `BSIM_PPROF=out.svg` gives a function-level flamegraph.

   Optimise the top entry first.
