#!/bin/bash
# Cancel queued (pending) pod jobs by label:  podcancel.sh <label> [label ...]
# Use it whenever the code or the question has moved on: outdated jobs waste the pod.
here=$(cd "$(dirname "$0")" && pwd)
for L in "$@"; do python3 "$here/pod.py" "rm -fv /workspace/q/pending/*_$L.job" 20 | grep -o "removed.*" ; done
