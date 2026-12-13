#!/bin/bash
# track.sh [SEEDS] : measure origin/main's defaults over the 15 battles and append a row to
# docs/research/audit/fidelity_log.md in a table for that scoring version.
set -e
N=${1:-8}; R=$(git rev-parse --show-toplevel); W=/tmp/claude-0/track; mkdir -p $W
git -C $R fetch -q origin main; SHA=$(git -C $R rev-parse --short origin/main)
[ -d $W/src ] || git -C $R worktree add -q --detach $W/src origin/main
git -C $W/src checkout -q --detach $SHA
(cd $W/src && CARGO_TARGET_DIR=$W/tgt cargo build --release -q -p battlesim-cli)
cd $W/src; SC=$(ls scenarios/*.json)
BSIM_TUNE= $W/tgt/release/battlesim eval $SC --runs $N --seed0 0 --json > $W/$SHA.json 2>/dev/null
python3 "$R/scripts/gate/track.py" "$W/$SHA.json" "$SHA" "$N" "$R/docs/research/audit/fidelity_log.md"
