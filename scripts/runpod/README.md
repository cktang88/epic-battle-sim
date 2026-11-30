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
1. Start a pod. A CPU pod with 8 vCPU is enough: the sim is CPU-bound.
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

## Daily use
```
scripts/runpod/pod.py 'nproc; uptime'                 # any command; exits with its exit code
git push                                              # the pod checks out your pushed HEAD ...
scripts/runpod/podsuite.sh base 4                     # ... plus your uncommitted diff: whole suite, 4 runs, in background
# edit something, then:
scripts/runpod/podsuite.sh myvariant 4                # each label gets its own worktree and target dir
scripts/runpod/podsuite.sh tuned 4 'BSIM_TUNE={"m_push":0.2}'
scripts/runpod/podget.sh base myvariant               # paired per-battle deltas plus the summed delta
```
Several labels can run at once; each uses `xargs -P8` over scenarios. A suite takes about 2 min on
8 vCPU (the host is shared, so expect about 2x a laptop, not 8x). The gain is that it runs in the
background while you keep working.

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
