#!/bin/bash
# Queue state on the pod: pending/running jobs, last worker log lines, CPU load.
here=$(cd "$(dirname "$0")" && pwd)
python3 "$here/pod.py" 'echo pending: $(ls /workspace/q/pending 2>/dev/null | sed "s/^[0-9]*_//; s/.job$//"); echo running: $(ls /workspace/q/running 2>/dev/null | sed "s/^[0-9]*_//; s/.job$//"); tail -4 /workspace/q/worker.log 2>/dev/null; uptime' 30
