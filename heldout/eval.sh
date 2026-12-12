#!/bin/sh
# Held-out validation: evaluate every held-out scenario. Usage: heldout/eval.sh [runs]
# Run from the repository root. Columns match scripts/eval_all.sh and report
# final battle fidelity, plain closeness and the legacy pass rate.
R=${1:-16}
cd "$(dirname "$0")/.." || exit 1
for s in heldout/scenarios/*.json; do
  out=$(${BSIM:-./target/release/battlesim} eval "$s" --runs $R 2>&1)
  bf=$(echo "$out" | awk '$1 == "BATTLE" && $2 == "FIDELITY" {print $NF; exit}')
  cl=$(echo "$out" | grep "HISTORICAL CLOSENESS" | sed 's/.*: \([0-9.]*%\).*/\1/')
  pr=$(echo "$out" | grep "HISTORICAL FIDELITY SCORE" | sed 's/.*: //')
  printf "%-28s fidelity %7s  closeness %7s  pass %7s\n" "$(basename $s .json)" "$bf" "$cl" "$pr"
  if [ -n "$VERBOSE" ]; then echo "$out"; fi
done
