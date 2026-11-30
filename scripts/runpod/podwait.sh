#!/bin/bash
# Block until a queued suite's results are on the pod, then print them (for agents: queue with
# podsuite.sh, do other work, then podwait.sh). podwait.sh <label> [max_minutes=90]
here=$(cd "$(dirname "$0")" && pwd)
L=$1; MAX=${2:-90}; t0=$(date +%s)
while true; do
  out=$(python3 "$here/pod.py" "test -f /workspace/res/$L.txt && cat /workspace/res/$L.txt || echo __PENDING__" 30 2>/dev/null)
  if grep -q BUILD_FAILED <<<"$out"; then echo "BUILD_FAILED: $L (fix the build, re-queue)"; exit 2; fi
  if ! grep -q "^__PENDING__" <<<"$out" && grep -qE '^[a-z_/]+\.json ' <<<"$out"; then
    grep -E '^[a-z_/]+\.json ' <<<"$out"; exit 0
  fi
  [ $(( ($(date +%s) - t0) / 60 )) -ge "$MAX" ] && { echo "timeout waiting for $L"; exit 1; }
  sleep 30
done
