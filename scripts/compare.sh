#!/bin/sh
# Paired comparison of two engine builds on the same seeds (eval seeds are fixed, 1..N).
# Usage: scripts/compare.sh OLD_BIN NEW_BIN [scenario.json ...]   (default: all scenarios)
# Runs 4 seeds, repeating close pairs on 6. NOISE controls the retry only.
# To retest an older behavior on the current scorer, use the same binary twice
# and set BSIM_BASE_TUNE and BSIM_VARIANT_TUNE to the two tuning JSON objects.
set -eu
OLD=$1; NEW=$2; shift 2
NOISE=${NOISE:-3}
[ $# -eq 0 ] && set -- scenarios/tests/*.json scenarios/*.json
T=$(mktemp -d) || exit 1
trap 'rm -rf "$T"' EXIT
versioned_score() {
  awk '
    $1 == "scoring" && $2 == "version:" && $3 ~ /^historical-v[0-9]+([.][0-9]+)*$/ {v=$3; versions++}
    $1 == "BATTLE" && $2 == "FIDELITY" && $NF ~ /^[0-9]+([.][0-9]+)?%$/ {
      sub(/%$/, "", $NF); score=$NF; scores++
    }
    END {
      if (versions != 1 || scores != 1 || 0 + score > 100) exit 1
      print v, score
    }' "$1"
}
version=
for s in "$@"; do
  b=$(basename "$s" .json)
  for n in 4 6; do
    BSIM_TUNE="${BSIM_BASE_TUNE-${BSIM_TUNE-}}" "$OLD" eval "$s" --runs "$n" > "$T/a"
    BSIM_TUNE="${BSIM_VARIANT_TUNE-${BSIM_TUNE-}}" "$NEW" eval "$s" --runs "$n" > "$T/c"
    if ! old=$(versioned_score "$T/a") || ! new=$(versioned_score "$T/c"); then
      echo "Missing or invalid scoring version or battle fidelity for $s. Rerun both sides with versioned builds." >&2
      exit 1
    fi
    version=${version:-${old% *}}
    if [ "${old% *}" != "$version" ] || [ "${new% *}" != "$version" ]; then
      echo "Incompatible scoring versions for $s (${old% *}, ${new% *}). Rerun the baseline and variant on the same scorer." >&2
      exit 1
    fi
    a=${old#* }
    c=${new#* }
    d=$(awk -v old="$a" -v new="$c" 'BEGIN {printf "%.1f", new - old}')
    awk -v d="$d" -v noise="$NOISE" 'BEGIN {exit !(d > -noise && d < noise)}' || break
  done
  asp=$(awk '/closeness .*battle weight/{printf "%s %s ", substr($1,1,3), $3}' "$T/c")
  printf "%-22s old %6s  new %6s  delta %6s  (%s, runs %d)  new: %s\n" "$b" "$a" "$c" "$d" "$version" "$n" "$asp"
done
