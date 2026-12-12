#!/bin/sh
# Evaluate every scenario (micro tests + historical battles). Usage: scripts/eval_all.sh [runs]
# Columns report final battle fidelity, plain closeness and the legacy pass rate.
R=${1:-6}
for s in scenarios/tests/*.json scenarios/*.json; do
  out=$(${BSIM:-./target/release/battlesim} eval "$s" --runs $R 2>&1)
  bf=$(echo "$out" | awk '$1 == "BATTLE" && $2 == "FIDELITY" {print $NF; exit}')
  cl=$(echo "$out" | grep "HISTORICAL CLOSENESS" | sed 's/.*: \([0-9.]*%\).*/\1/')
  pr=$(echo "$out" | grep "HISTORICAL FIDELITY SCORE" | sed 's/.*: //')
  printf "%-28s fidelity %7s  closeness %7s  pass %7s\n" "$(basename $s .json)" "$bf" "$cl" "$pr"
done
