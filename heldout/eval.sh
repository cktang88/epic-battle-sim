#!/bin/sh
# Held-out validation: evaluate every held-out scenario. Usage: heldout/eval.sh [runs]
# Run from the repository root. Columns as in scripts/eval_all.sh: battle fidelity
# (aspect-weighted closeness to history), plain closeness, pass-rate.
R=${1:-16}
cd "$(dirname "$0")/.." || exit 1
for s in heldout/scenarios/*.json; do
  out=$(${BSIM:-./target/release/battlesim} eval "$s" --runs $R 2>&1)
  bf=$(echo "$out" | grep "BATTLE FIDELITY" | sed 's/.*: //')
  cl=$(echo "$out" | grep "HISTORICAL CLOSENESS" | sed 's/.*: \([0-9.]*%\).*/\1/')
  pr=$(echo "$out" | grep "HISTORICAL FIDELITY SCORE" | sed 's/.*: //')
  printf "%-28s fidelity %7s  closeness %7s  pass %7s\n" "$(basename $s .json)" "$bf" "$cl" "$pr"
  if [ -n "$VERBOSE" ]; then echo "$out"; fi
done
