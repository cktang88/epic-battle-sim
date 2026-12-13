#!/bin/bash
# Queue a whole-suite run on the pod for local HEAD + uncommitted diff, and return at once.
#   scripts/runpod/podsuite.sh <label> [runs=4] ['ENV=value', e.g. 'BSIM_TUNE={"m_push":0.2}'] [scenario glob]
# NOTE: the diff of the checkout you run it from is shipped -- agents must run it from their own
# worktree (never the shared main checkout, where someone may be mid-edit). A build failure is
# reported as BUILD_FAILED in the results.
# The pod's worker (qworker.sh) runs queued jobs back to back at full parallelism; queue several so
# the pod never idles. Results: podget.sh. Queue state: podq.sh. HEAD must be pushed.
set -e
here=$(cd "$(dirname "$0")" && pwd); cd "$here/../.."
L=$1; R=${2:-4}; ENVX=${3:-}; SCEN=${4:-}; S0=${5:-0}   # 5th arg: seed offset (seeds S0+1..S0+R)
# bare battle names ("cannae") mean scenarios/cannae.json; a name that matches no file is an error
# (the worker would otherwise eval nothing and report an empty, silently void, result)
if [ -n "$SCEN" ]; then
  S2=""; for x in $SCEN; do case "$x" in *.json|*/*|*\**) ;; *) x="scenarios/$x.json";; esac
    case "$x" in *\**) ;; *) [ -f "$x" ] || { echo "podsuite: no scenario $x" >&2; exit 2; };; esac; S2="$S2 $x"; done
  SCEN=${S2# }
fi
# 4 seeds per job by default policy; more seeds only through podab.sh's staged extension
if [ "$R" -gt 4 ] && [ -z "$POD_ALLOW_RUNS" ]; then echo "Runs capped at 4. Use POD_AB_SEEDS with podab.sh for more seeds." >&2; R=4; fi
H=$(git rev-parse HEAD)
P="$here/pod.py"
# uploads fail now and then under load: retry with backoff
put() { for i in 1 2 3 4 5; do python3 "$P" --put "$@" >/dev/null 2>&1 && return 0; sleep $((i*4)); done; echo "upload failed: $2" >&2; return 1; }
git add -N crates scenarios  # include new files in the diff
TMPD=$(mktemp -d); trap 'rm -rf "$TMPD"' EXIT
git diff --binary HEAD -- crates scenarios > "$TMPD/d.patch"
: > "$TMPD/env.sh"
if [ -n "$ENVX" ]; then printf 'export %s=%q\n' "${ENVX%%=*}" "${ENVX#*=}" > "$TMPD/env.sh"; fi
# re-queuing a label replaces its outdated pending job(s)
python3 "$P" "mkdir -p /workspace/q/pending; rm -f /workspace/res/$L.txt /workspace/q/pending/*_$L.job" 30 >/dev/null
PATCH=
if [ -s "$TMPD/d.patch" ]; then
  PATCH=/workspace/q/$L.patch
  put "$TMPD/d.patch" "$PATCH"
else
  python3 "$P" "rm -f /workspace/q/$L.patch" 20 >/dev/null
fi
{ echo "L=$L"; echo "H=$H"; echo "R=$R"; echo "PATCH=$PATCH"; echo "ENVF=/workspace/q/$L.env"; [ -n "$SCEN" ] && echo "SCEN='$SCEN'"; echo "S0=$S0"; } > "$TMPD/job"
put "$TMPD/env.sh" /workspace/q/$L.env
# Upload beside it and rename. A running shell keeps its old copy until
# restart. Do not enqueue a job if the versioned worker failed to upload.
put "$here/qworker.sh" /workspace/q/qworker.sh.new
python3 "$P" "cmp -s /workspace/q/qworker.sh.new /workspace/qworker.sh || mv /workspace/q/qworker.sh.new /workspace/qworker.sh" 20 >/dev/null
put "$TMPD/job" "/workspace/q/pending/$(date +%s%N)_$L.job"
python3 "$P" "pgrep -f qworker.sh >/dev/null || (nohup bash /workspace/qworker.sh > /dev/null 2>&1 &); echo queued" 30 | grep -o queued | head -1
echo "queued $L"
