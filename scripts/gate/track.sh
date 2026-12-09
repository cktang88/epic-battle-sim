#!/bin/bash
# track.sh [SEEDS] : measure origin/main's defaults over the 15 battles and append a row to
# docs/research/audit/fidelity_log.md (the build-it-right program's dip-and-rise record).
set -e
N=${1:-8}; R=$(git rev-parse --show-toplevel); W=/tmp/claude-0/track; mkdir -p $W
git -C $R fetch -q origin main; SHA=$(git -C $R rev-parse --short origin/main)
[ -d $W/src ] || git -C $R worktree add -q --detach $W/src origin/main
git -C $W/src checkout -q --detach $SHA
(cd $W/src && CARGO_TARGET_DIR=$W/tgt cargo build --release -q -p battlesim-cli)
cd $W/src; SC=$(ls scenarios/*.json)
$W/tgt/release/battlesim eval $SC --runs $N --seed0 0 --json > $W/$SHA.json 2>/dev/null
python3 - $W/$SHA.json $SHA $N $R/docs/research/audit/fidelity_log.md <<'PY'
import json,sys,os,datetime
d=json.load(open(sys.argv[1])); b={x['scenario']:x['fidelity'] for x in d['battles']}
names=sorted(b); f=sys.argv[4]
if not os.path.exists(f):
    open(f,'w').write("# Fidelity log (main's defaults, re-measured as the build-it-right program lands)\n\n"
      "Each row: `scripts/gate/track.sh`, 15 battles x seeds 1-N at origin/main. Noise at 8 seeds: about 2-3 points a battle, 0.5 on the mean.\n\n"
      "| UTC | main | seeds | mean | "+" | ".join(n[:5] for n in names)+" |\n|"+"---|"*(4+len(names))+"\n")
t=datetime.datetime.utcnow().strftime('%m-%d %H:%M')
open(f,'a').write(f"| {t} | {sys.argv[2]} | {sys.argv[3]} | {sum(b.values())/len(b):.1f} | "+" | ".join(f"{b[n]:.1f}" for n in names)+" |\n")
print(f"mean {sum(b.values())/len(b):.2f}")
PY
