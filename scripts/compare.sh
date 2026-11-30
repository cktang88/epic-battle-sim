#!/bin/sh
# Paired comparison of two engine builds on the same seeds (eval seeds are fixed, 1..N).
# Usage: scripts/compare.sh OLD_BIN NEW_BIN [scenario.json ...]   (default: all scenarios)
# Runs 4 seeds; if |delta| < NOISE (3 points) re-runs with 6 before calling it.
# Score = BATTLE FIDELITY: per-aspect closeness to history (objective, position, event, losses,
# leaders) weighted by each battle's grading block. Battles run one at a time: each eval already
# uses every core.
OLD=$1; NEW=$2; shift 2
NOISE=${NOISE:-3}
[ $# -eq 0 ] && set -- scenarios/tests/*.json scenarios/*.json
T=$(mktemp -d)
for s in "$@"; do
  b=$(basename "$s" .json)
  for n in 4 6; do
    "$OLD" eval "$s" --runs $n > $T/a 2>&1; "$NEW" eval "$s" --runs $n > $T/c 2>&1
    a=$(grep "BATTLE FIDELITY" $T/a | sed 's/.*: \([0-9.]*\)%.*/\1/'); c=$(grep "BATTLE FIDELITY" $T/c | sed 's/.*: \([0-9.]*\)%.*/\1/')
    d=$(echo "$c - $a" | bc)
    [ "$(echo "${d#-} < $NOISE" | bc)" = 1 ] || break
  done
  asp=$(awk '/closeness .*battle weight/{printf "%s %s ", substr($1,1,3), $3}' $T/c)
  printf "%-22s old %6s  new %6s  delta %6s  (runs %d)  new: %s\n" "$b" "$a" "$c" "$d" $n "$asp"
done
rm -rf $T
