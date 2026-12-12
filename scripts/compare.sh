#!/bin/sh
# Paired comparison of two engine builds on the same seeds (eval seeds are fixed, 1..N).
# Usage: scripts/compare.sh OLD_BIN NEW_BIN [scenario.json ...]   (default: all scenarios)
# Runs 4 seeds; if |delta| < NOISE (3 points) re-runs with 6 before calling it.
# Compare the final battle fidelity that each build reports, including any
# per-seed outcome ceiling. Each eval already uses every core.
OLD=$1; NEW=$2; shift 2
NOISE=${NOISE:-3}
[ $# -eq 0 ] && set -- scenarios/tests/*.json scenarios/*.json
T=$(mktemp -d) || exit 1
trap 'rm -rf "$T"' EXIT
battle_fidelity() {
  awk '$1 == "BATTLE" && $2 == "FIDELITY" && $NF ~ /^[0-9]+([.][0-9]+)?%$/ {
    sub(/%$/, "", $NF)
    print $NF
    exit
  }' "$1"
}
for s in "$@"; do
  b=$(basename "$s" .json)
  for n in 4 6; do
    "$OLD" eval "$s" --runs $n > $T/a 2>&1; "$NEW" eval "$s" --runs $n > $T/c 2>&1
    a=$(battle_fidelity "$T/a")
    c=$(battle_fidelity "$T/c")
    if [ -z "$a" ] || [ -z "$c" ]; then
      echo "Missing battle fidelity for $s" >&2
      exit 1
    fi
    d=$(awk -v old="$a" -v new="$c" 'BEGIN {printf "%.1f", new - old}')
    awk -v d="$d" -v noise="$NOISE" 'BEGIN {exit !(d > -noise && d < noise)}' || break
  done
  asp=$(awk '/closeness .*battle weight/{printf "%s %s ", substr($1,1,3), $3}' $T/c)
  printf "%-22s old %6s  new %6s  delta %6s  (runs %d)  new: %s\n" "$b" "$a" "$c" "$d" $n "$asp"
done
