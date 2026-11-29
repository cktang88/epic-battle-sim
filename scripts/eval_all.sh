#!/bin/sh
# Evaluate every scenario (micro tests + historical battles). Usage: scripts/eval_all.sh [runs]
# Columns: battle fidelity (aspect-weighted closeness to history), plain closeness, pass-rate.
R=${1:-32}
for s in scenarios/tests/*.json scenarios/*.json; do
  out=$(${BSIM:-./target/release/battlesim} eval "$s" --runs $R 2>&1)
  bf=$(echo "$out" | grep "BATTLE FIDELITY" | sed 's/.*: //')
  cl=$(echo "$out" | grep "HISTORICAL CLOSENESS" | sed 's/.*: \([0-9.]*%\).*/\1/')
  pr=$(echo "$out" | grep "HISTORICAL FIDELITY SCORE" | sed 's/.*: //')
  printf "%-28s fidelity %7s  closeness %7s  pass %7s\n" "$(basename $s .json)" "$bf" "$cl" "$pr"
done
