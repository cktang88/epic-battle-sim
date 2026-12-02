# Running heavy sim jobs on a RunPod pod

Use this when you need many runs: full-suite evals, ablations, held-out checks. It works from sandboxes
that only allow outbound HTTPS, which includes Claude Code cloud sessions: **SSH (TCP 22) is blocked
there, and so is a raw TCP proxy tunnel**. These scripts drive the pod's **GoTTY web terminal** over
HTTPS/websocket instead.

## Secrets: never commit them
- `RUNPOD_TERM_URL`: the pod's web-terminal URL, `https://<podid>-<port>.proxy.runpod.net/<secret-path>/`.
  The path is a credential: anyone with it gets a root shell on the pod.
- A RunPod API key (`rpa_...`), if you use the API.
- SSH keys.

Keep these in environment variables or a file outside the repo (e.g. a scratch dir with mode 600).
Do not paste them into scripts, docs, commits or PRs.

## One-time setup
1. Start a pod. The current pod is a 16-vCPU CPU pod; the sim is CPU-bound, so more cores help directly.
2. Attach a network volume at `/workspace`. It persists across stops. The root disk is wiped when the
   pod stops.
3. Start the web terminal on the pod (RunPod's "Enable Web Terminal") and copy its URL into
   `RUNPOD_TERM_URL`.
4. Locally:
   ```
   pip install websocket-client
   ```
   Behind a TLS-intercepting proxy, also `export SSL_CERT_FILE=<ca bundle>`.
5. Put the bootstrap script on the volume once:
   ```
   scripts/runpod/pod.py "cat > /workspace/bootstrap.sh <<'EOF'
   $(cat scripts/runpod/bootstrap.sh)
   EOF"
   ```
   Then run `scripts/runpod/pod.py 'bash /workspace/bootstrap.sh' 600`. It installs Rust on the root
   disk, clones the repo and builds, in about 1 min. Re-run it after every pod restart (podsuite.sh
   does this automatically).

`/workspace` (geesefs FUSE) cannot execute binaries, so the toolchain and `target/` live on the root
disk. Results go to `/workspace/res/`.

## Daily use: the job queue
The pod runs a worker, `qworker.sh` (`/workspace/qworker.sh`, started automatically, and restarted into a
new version when `podsuite.sh` uploads one). It takes queued jobs one at a time (`JOBS=1`), and each job uses
every core:
- **One pooled eval per job.** The whole job is a single `battlesim eval <all scenarios> --runs R` process, so
  every (scenario, seed) run shares one rayon pool of `nproc` threads and the cores stay busy until the job's
  last run. The worker splits the output back into one file per scenario.
- **Binary cache per (commit, patch).** The build goes to `/root/bincache/<key>/battlesim`, keyed on the commit
  and the md5 of the shipped patch. An A/B's base and variant differ only in `BSIM_TUNE`, so they build once
  between them; builds share one target dir and run one at a time.

**Keep the queue stocked**: queue the baseline and every variant you need up front, then go on working locally.
```
scripts/runpod/pod.py 'nproc; uptime'                     # any command; exits with its exit code
git push                                                  # jobs check out your pushed HEAD ...
scripts/runpod/podsuite.sh base 6                         # ... plus your uncommitted diff (returns at once)
scripts/runpod/podsuite.sh tuned 6 'BSIM_TUNE={"m_push":0.2}'
scripts/runpod/podsuite.sh ancient 6 '' 'scenarios/cannae.json scenarios/zama.json'   # subset
scripts/runpod/podq.sh  (cancel outdated pending jobs: scripts/runpod/podcancel.sh <label>...)                                    # pending / running / worker log / load
scripts/runpod/podget.sh base tuned                       # paired per-battle deltas + summed delta
```
- Each job gets a fresh source worktree in `/dev/shm`, deleted when the job ends (the scenarios come from it,
  since a patch may change them). The 40 most recent cached binaries are kept.
- Before each job, if the root disk is over 80%, the worker clears the shared target dir, the binary cache and
  the cargo caches.
- Results persist in `/workspace/res/`. The queue lives in `/workspace/q/{pending,running,done}`,
  and the log is `/workspace/q/worker.log`.
- A full suite (15 battles and the micro tests) at 4 seeds takes about 75 s on the 16-vCPU pod, plus about 27 s
  to build when the binary is not cached; 16 seeds take about 3-4 min.

## Profiling
- `BSIM_PROF=1 battlesim run <scenario>` prints wall time per tick phase.
- `cargo build --release --features prof -p battlesim-cli`, then
  `BSIM_PPROF=flame.svg battlesim run <scenario>`. This is a sampling profiler (pprof crate): it
  writes a flamegraph and prints the top functions by self time. It needs no kernel `perf` access;
  `perf` is disabled on RunPod pods (`perf_event_paranoid=4`).

## Gotchas
- The terminal drops large websocket frames. `pod.py` sends input in 200-byte pieces, and
  `podsuite.sh` uploads the diff in 3 KB chunks.
- `ssh.runpod.io` and the pod's public SSH port are unreachable from HTTPS-only sandboxes.
- RunPod's REST host `rest.runpod.io` may not resolve from some sandboxes. The hosted MCP server
  `https://mcp.runpod.io/` (Bearer API key) works for listing pods. Running commands through it
  (`exec-pod`) needs an API key with pod-exec permission.

## Build flags (measured on Cannae, seed 1)
| Build | Time |
|---|---|
| Release profile (`opt-level=3`, thin LTO, `codegen-units=1`) | 8.8 s |
| `+ RUSTFLAGS="-C target-cpu=native"` | 8.5 s (-3.5%) |
| Fat LTO + `panic=abort` | no gain |

Use `target-cpu=native` only for local or pod-only binaries: it is not portable. It may also change
floating-point results on other CPUs (FMA); results were identical here, but check before mixing
machines in one comparison.

## For agents: run evals on the pod, not locally

The local container has 4 cores; the pod has 16 and a queue. Put the pod's web-terminal URL in
`~/.config/runpod_term_url` (local, untracked; never commit it) and every script finds it.

    scripts/runpod/podsuite.sh myexp 16 'BSIM_TUNE={"x":1}' 'scenarios/cannae.json scenarios/zama.json'
    scripts/runpod/podsuite.sh mybase 16 '' 'scenarios/cannae.json scenarios/zama.json'
    scripts/runpod/podwait.sh myexp           # blocks until done, prints  <scenario> <fidelity>
    scripts/runpod/podget.sh mybase myexp     # paired deltas
    scripts/runpod/podfull.sh myexp cannae 'close|\['   # checkpoint table of one scenario

Labels must be unique. The job runs HEAD plus your uncommitted diff of crates/ and scenarios/, and
HEAD must be pushed. `podsuite.sh` caps a job at 4 runs unless `POD_ALLOW_RUNS=1` is set (more seeds normally
go through `podab.sh`'s staged extension, or a 5th-argument seed offset). Keep local runs to single-seed traces and debugging.

## Deciding a switch: sequential A/B (start at 4 seeds)

    scripts/runpod/podab.sh flankX '{"flank_free":27}'            # whole suite
    scripts/runpod/podab.sh pushY '{"push_depth_k":1}' 'scenarios/leuctra.json scenarios/pydna.json'

Runs base and variant on seeds 1-4, then adds seeds 5-8, 9-16 and 17-24 only while the summed
real-battle delta is inside 2.5 sigma of paired seed noise (thresholds 40/28/20/16 points at 4/8/16/24
seeds; per-seed sd of the summed delta ~32, measured by pairing seeds against a 0.5 s change of one
constant; 2.5 rather than 2 sigma because of the four looks). Clear wins and losses are
decided at 4 seeds; only close calls pay for 24. `podsuite.sh` takes a 5th argument, the seed offset.
