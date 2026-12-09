#!/bin/bash
# scripts/gate/gate.sh OUT TUNE_JSON_FILE [BIN]
# The adoption gate for an engine switch (see docs/research/WORKFLOW.md). Resumable: re-run after an interruption.
#   1. score: 15 battles x seeds 1-24 in 6 paired chunks of 4 (variant, then defaults, same seeds)
#   2. invariants: battlesim inv, 15 battles x seeds 1-4, variant
#   3. audits: snapshots with cell outlines, 15 battles x seeds 1-4, both sides; realism_audit --cells, formation_audit
# Run from the repository root. BIN defaults to target/release/battlesim (build it first: cargo build --release -p battlesim-cli).
set -u
O=$1; T=$(tr -d '\n' < "$2"); B=${3:-target/release/battlesim}; mkdir -p "$O/v" "$O/b"
SC=$(ls scenarios/*.json)
for s0 in 0 4 8 12 16 20; do
  for side in v b; do f=$O/$side/c$s0.txt; [ -s "$f" ] && continue; TT=""; [ $side = v ] && TT="$T"
    BSIM_TUNE="$TT" $B eval $SC --runs 4 --seed0 $s0 > "$f.tmp" 2>&1 && mv "$f.tmp" "$f"; done
  echo "score chunk $s0 $(date +%H:%M)"
done
python3 scripts/gate/compare.py "$O" > "$O/score.txt"; cat "$O/score.txt"
if [ ! -s "$O/inv.txt" ]; then
  for s in 1 2 3 4; do echo "$SC" | tr ' ' '\n' | BSIM_TUNE="$T" xargs -P"$(nproc)" -I@@ sh -c "$B inv @@ --seed $s 2>&1 | tail -1 | sed 's|^|s$s |'" >> "$O/inv.tmp"; done
  mv "$O/inv.tmp" "$O/inv.txt"
fi
python3 scripts/gate/inv_summary.py "$O/inv.txt"
for side in b v; do D=$O/snap_$side; mkdir -p "$D"; [ -s "$D/formation.txt" ] && continue; TT=""; [ $side = v ] && TT="$T"
  for s in 1 2 3 4; do echo "$SC" | tr ' ' '\n' | BSIM_TUNE="$TT" BSIM_SNAP_OUTLINE=1 xargs -P"$(nproc)" -I@@ sh -c "n=\$(basename @@ .json); $B run @@ --seed $s --snap $D/\${n}_$s.jsonl --snap-every 120 >/dev/null 2>&1"; done
  for f in "$D"/*.jsonl; do n=$(basename "$f" .jsonl); b=${n%_*}; python3 scripts/analysis/realism_audit.py "$f" --every=120 --cells --scen=scenarios/$b.json > "$D/$n.aud" 2>&1; done
  python3 scripts/analysis/formation_audit.py "$D" > "$D/formation.txt" 2>&1; rm -f "$D"/*.jsonl
done
python3 scripts/gate/audit_compare.py "$O"
echo GATE_DONE
