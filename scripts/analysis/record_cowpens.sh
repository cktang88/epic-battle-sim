#!/usr/bin/env bash
# Reproduce the historical comparison. The new attack retargeting rule changes
# the run before either order is tested. Keep the experiment on its original CLI.
set -euo pipefail
cd "$(dirname "$0")/../.."
cli=${BSIM:-}
if [[ -z "$cli" ]]; then
    cli=$(bash scripts/analysis/replay_cli.sh)
fi
[[ -x "$cli" ]] || { echo "Missing replay CLI at $cli" >&2; exit 1; }
unset BSIM_TUNE
export BSIM_SNAP_OUTLINE=1

work=$(mktemp -d "${TMPDIR:-/tmp}/cowpens-replay.XXXXXXXX")
printf 'Recording directory %s\n' "$work"
mkdir "$work/terrain"
cp scenarios/terrain/cowpens.u16 "$work/terrain/"
cp scenarios/cowpens.json "$work/REVISED.json"

# Keep the line deployment and the half-strength arrival condition in both runs.
python3 -B - "$work" <<'PY'
import json
from pathlib import Path
import sys

work = Path(sys.argv[1])
scene = json.loads((work / 'REVISED.json').read_text(encoding='utf-8'))
checks = [condition['enemy_near'] for order in scene['script']
          if order.get('at') == '07:23' and order.get('to') == 'howard'
          for condition in order['sourced_when']['all'] if 'enemy_near' in condition]
if len(checks) != 1 or checks[0].get('reached_only') is not True:
    raise SystemExit("Expected Howard's 07:23 proximity check with reached_only enabled")
checks[0]['reached_only'] = False
(work / 'LINE.json').write_text(json.dumps(scene, ensure_ascii=False, indent=1), encoding='utf-8')
PY

record() {
    local tag=$1 scenario=$2
    shift 2
    "$cli" run "$work/$scenario.json" --seed 2 --snap-every 2 --snap-loose-dots --inv "$@" \
        --snap "$work/$tag.snap" > "$work/$tag.log"
}
record LINE LINE --until 07:31
record REVISED REVISED
BSIM_TUNE='{"route_march_k":2}' record TRIAL REVISED
python3 -B scripts/analysis/cowpens_replay.py "$work/LINE.snap" "$work/REVISED.snap" "$work/OUT.mp4"
printf 'Video %s/OUT.mp4\n' "$work"
python3 -B scripts/analysis/cowpens_route.py "$work/REVISED.snap" "$work/TRIAL.snap" "$work/ROUTE.mp4"
printf 'Video %s/ROUTE.mp4\n' "$work"
