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
3. **Push HEAD**, then launch suites in the background:
   ```
   scripts/runpod/podsuite.sh <label> 4 ['ENV=...']
   ```
   Launch the baseline and each variant under its own label. Several can run at once.
4. **Keep working locally** (tracing, research, the next variant) while they run. Do not sleep-poll.
   Check later with `scripts/runpod/podget.sh <base> <variant>` and judge by the paired per-battle
   deltas, not one number.
5. **Profiling:**
   - `BSIM_PROF=1` gives the phase table.
   - `--features prof` with `BSIM_PPROF=out.svg` gives a function-level flamegraph.

   Optimise the top entry first.
