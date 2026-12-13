#!/bin/bash
# podab.sh LABEL VARIANT_TUNE [SCENARIOS] [BASE_TUNE]
# A fresh pair always recomputes the baseline. Set POD_AB_SEEDS to 8, 16
# or 24 to request more than four seeds. The former noise thresholds
# predate outcome ceilings, so only observed paired changes are reported.
set -eo pipefail
if [[ $# -lt 2 || $# -gt 4 ]]; then
  echo "usage: podab.sh LABEL VARIANT_TUNE [SCENARIOS] [BASE_TUNE]" >&2
  exit 2
fi
here=$(cd "$(dirname "$0")" && pwd)
export POD_ALLOW_RUNS=1
L=$1; VT=$2; SCEN=${3:-}; BT=${4:-'{}'}
limit=${POD_AB_SEEDS:-4}
case "$limit" in
  4|8|16|24) ;;
  *) echo "POD_AB_SEEDS must be 4, 8, 16 or 24" >&2; exit 2 ;;
esac
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
results=()
for stage in 4:0 4:4 8:8 8:16; do
  R=${stage%%:*}; S0=${stage#*:}; n=$((S0+R))
  "$here/podsuite.sh" "${L}_b$n" "$R" "BSIM_TUNE=$BT" "$SCEN" "$S0" | tail -1
  "$here/podsuite.sh" "${L}_v$n" "$R" "BSIM_TUNE=$VT" "$SCEN" "$S0" | tail -1
  "$here/podwait.sh" "${L}_b$n" > "$tmp/b$n"
  "$here/podwait.sh" "${L}_v$n" > "$tmp/v$n"
  results+=("$tmp/b$n" "$tmp/v$n")
  python3 "$here/paired_scores.py" --staged "${results[@]}"
  if [[ $n == "$limit" ]]; then break; fi
done
