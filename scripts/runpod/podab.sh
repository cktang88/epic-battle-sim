#!/bin/bash
# Sequential A/B on the pod: start at 4 seeds and add seeds only while the result is unclear.
#   podab.sh <label> '<BSIM_TUNE json for the variant>' [scenario glob] [base tune json, default {}]
# Stages: seeds 1-4, 5-8, 9-16, 17-24 (cumulative 4, 8, 16, 24). After each stage the summed delta
# over real battles (not tests/) is compared with 2.5 sigma of paired seed noise. The per-seed sd of the
# summed 15-battle delta is ~32 (measured by pairing every seed against a 0.5 s change of one constant,
# bout_lull_s 90 -> 90.5: sd 28-36; a truly null switch gives identical runs and cannot measure it), so
# sigma(mean of n seeds) = 32/sqrt(n). 2.5 sigma (not 2) because podab looks up to four times: thresholds
# 40, 28, 20, 16 at 4, 8, 16, 24 seeds (null false-verdict rate ~5% over the four looks; 2 sigma gave ~12%,
# the old 24/17/12/10 gave 23-41%). Stops early when the variant is clearly better or worse. Run it from your own worktree (the diff is shipped).
here=$(cd "$(dirname "$0")" && pwd)
export POD_ALLOW_RUNS=1
L=$1; VT=$2; SCEN=${3:-}; BT=${4:-'{}'}
stages="4:0 4:4 8:8 8:16"; acc=$(mktemp); : > "$acc"
for st in $stages; do
  R=${st%%:*}; S0=${st#*:}; n=$((S0+R))
  "$here/podsuite.sh" ${L}_b$n "$R" "BSIM_TUNE=$BT" "$SCEN" "$S0" | tail -1
  "$here/podsuite.sh" ${L}_v$n "$R" "BSIM_TUNE=$VT" "$SCEN" "$S0" | tail -1
  b=$("$here/podwait.sh" ${L}_b$n) || { echo "$b"; exit 2; }
  v=$("$here/podwait.sh" ${L}_v$n) || { echo "$v"; exit 2; }
  join <(sort <<<"$b") <(sort <<<"$v") | awk -v r=$R '{print $1, $2, $3, r}' >> "$acc"
  out=$(python3 - "$acc" "$n" <<'PY'
import sys, collections
acc, n = sys.argv[1], int(sys.argv[2])
sb, sv, w = collections.defaultdict(float), collections.defaultdict(float), collections.defaultdict(float)
for line in open(acc):
    k, b, v, r = line.split(); r = float(r)
    sb[k] += float(b) * r; sv[k] += float(v) * r; w[k] += r
rows = sorted((k, sb[k] / w[k], sv[k] / w[k]) for k in w)
real = sum(v - b for k, b, v in rows if not k.startswith('tests/'))
thr = 2.5 * 32 / n ** 0.5
for k, b, v in rows:
    print(f"  {k:<36} {b:6.1f} {v:6.1f} {v-b:+6.1f}")
verdict = 'BETTER' if real > thr else 'WORSE' if real < -thr else 'UNCLEAR'
print(f"seeds {n}: real-battle sum delta {real:+.1f} (threshold +-{thr:.0f}) -> {verdict}")
PY
)
  echo "$out" | tail -1
  if ! grep -q UNCLEAR <<<"$(tail -1 <<<"$out")" || [ "$n" -ge 24 ]; then echo "$out"; exit 0; fi
done
