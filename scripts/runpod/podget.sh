#!/bin/bash
# Show suite results from the pod:  podget.sh <label>   or   podget.sh <base> <variant>  (paired deltas)
here=$(cd "$(dirname "$0")" && pwd)
if [ -z "$2" ]; then python3 "$here/pod.py" "cat /workspace/res/$1.txt 2>/dev/null || echo pending" 30
else python3 "$here/pod.py" "join /workspace/res/$1.txt /workspace/res/$2.txt | awk '{d=\$3-\$2; s+=d; if (\$1 !~ /^tests/) {r+=d; n++}; printf \"%-34s %6.1f %6.1f %+6.1f\n\",\$1,\$2,\$3,d} END{printf \"sum delta %+.1f   real battles (%d) %+.1f\n\",s,n,r}'" 30; fi
