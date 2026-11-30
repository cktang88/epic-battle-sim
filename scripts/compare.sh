#!/bin/sh
# Paired comparison of two engine builds on the same seeds (eval seeds are fixed, 1..N).
# Usage: scripts/compare.sh OLD_BIN NEW_BIN [scenario.json ...]   (default: all scenarios)
# Runs 4 seeds; if |delta| < NOISE (3 points) adds 2 more (6 total) before calling it.
# Score = BATTLE FIDELITY: per-aspect closeness to history (objective, position, event, losses,
# leaders) weighted by each battle's grading block. Battles run one at a time: each eval already
# uses every core.
OLD=$1; NEW=$2; shift 2
NOISE=${NOISE:-3}
[ $# -eq 0 ] && set -- scenarios/tests/*.json scenarios/*.json
fid() { $1 eval "$2" --runs $3 2>&1 | grep "BATTLE FIDELITY" | sed 's/.*: \([0-9.]*\)%.*/\1/'; }
asp() { $1 eval "$2" --runs $3 2>&1 | awk '/closeness .*battle weight/{printf "%s %s ", substr($1,1,3), $3}'; }
for s in "$@"; do
  b=$(basename "$s" .json); n=4
  a=$(fid "$OLD" "$s" $n); c=$(fid "$NEW" "$s" $n)
  d=$(echo "$c - $a" | bc)
  if [ "$(echo "${d#-} < $NOISE" | bc)" = 1 ]; then
    n=6; a=$(fid "$OLD" "$s" $n); c=$(fid "$NEW" "$s" $n); d=$(echo "$c - $a" | bc)
  fi
  printf "%-22s old %6s  new %6s  delta %6s  (runs %d)  new aspects: %s\n" "$b" "$a" "$c" "$d" $n "$(asp "$NEW" "$s" $n)"
done
