#!/bin/sh
# Evaluate every scenario (micro tests + historical battles). Usage: scripts/eval_all.sh [runs]
R=${1:-32}
for s in scenarios/tests/*.json scenarios/*.json; do
  printf "%-40s " "$(basename $s .json)"
  ${BSIM:-./target/release/battlesim} eval "$s" --runs $R 2>&1 | tail -1 | sed 's/.*SCORE: //'
done
