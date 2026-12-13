#!/bin/bash
# Block until a queued suite's results are on the pod, then print them (for agents: queue with
# podsuite.sh, do other work, then podwait.sh). podwait.sh <label> [max_minutes=90]
here=$(cd "$(dirname "$0")" && pwd)
L=$1; MAX=${2:-90}; t0=$(date +%s)
while true; do
  out=$(python3 "$here/pod.py" "test -f /workspace/res/$L.txt && cat /workspace/res/$L.txt || echo __PENDING__" 30 2>/dev/null)
  if grep -Eq 'BUILD_FAILED|EVAL_FAILED' <<<"$out"; then echo "$L $out" >&2; exit 2; fi
  if ! grep -q "^__PENDING__" <<<"$out" && grep -qE '^[^[:space:]]+\.json ' <<<"$out"; then
    grep -E '^# scoring_version |^[^[:space:]]+\.json ' <<<"$out"; exit 0
  fi
  [ $(( ($(date +%s) - t0) / 60 )) -ge "$MAX" ] && { echo "timeout waiting for $L"; exit 1; }
  sleep 30
done
