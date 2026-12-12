#!/bin/bash
# scripts/gate/gate.sh OUT TUNE_JSON_FILE [BIN]
# From the repository root. Use an empty OUT for the first run, then resume
# with identical inputs. compare.py OUT reads a completed gate without running it.
# The archived candidate_g1ft.json matches current defaults and gives an identical control.
#   1. score: 15 battles x seeds 1-24 in 6 paired chunks of 4
#   2. invariants: battlesim inv, seeds 1-4, variant
#   3. audits: snapshots with cell outlines, seeds 1-4, both sides
set -euo pipefail
O=$1
B=${3:-target/release/battlesim}
T=$(<"$2")
mkdir -p "$O"
exec 9<"$O"
flock -n 9 || { echo "Gate already running in $O" >&2; exit 1; }
python3 scripts/gate/compare.py "$O" --evaluate "$2" "$B"

SC=(scenarios/*.json)
workers=$(nproc)
if [ ! -s "$O/inv.txt" ]; then
  : > "$O/inv.tmp"
  for s in 1 2 3 4; do
    printf '%s\0' "${SC[@]}" | BSIM_TUNE="$T" xargs -0 -P "$workers" -n 1 bash -ec '
      result=$("$1" inv "$3" --seed "$2")
      printf "s%s %s\n" "$2" "$result"
    ' _ "$B" "$s" >> "$O/inv.tmp"
  done
  mv "$O/inv.tmp" "$O/inv.txt"
fi
python3 scripts/gate/inv_summary.py "$O/inv.txt"
for side in b v; do
  D=$O/snap_$side
  mkdir -p "$D"
  [ -s "$D/formation.txt" ] && continue
  TT=""
  [ "$side" = v ] && TT="$T"
  for s in 1 2 3 4; do
    printf '%s\0' "${SC[@]}" | BSIM_TUNE="$TT" BSIM_SNAP_OUTLINE=1 xargs -0 -P "$workers" -n 1 bash -c '
      n=$(basename "$4" .json)
      "$1" run "$4" --seed "$2" --snap "$3/${n}_$2.jsonl" --snap-every 120 >/dev/null
    ' _ "$B" "$s" "$D"
  done
  for f in "$D"/*.jsonl; do
    n=$(basename "$f" .jsonl)
    b=${n%_*}
    python3 scripts/analysis/realism_audit.py "$f" --every=120 --cells --scen="scenarios/$b.json" > "$D/$n.aud"
  done
  python3 scripts/analysis/formation_audit.py "$D" > "$D/formation.tmp"
  mv "$D/formation.tmp" "$D/formation.txt"
  rm -f "$D"/*.jsonl
done
python3 scripts/gate/audit_compare.py "$O"
echo GATE_DONE
