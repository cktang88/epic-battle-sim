#!/bin/bash
# Run the whole scenario suite on the pod IN THE BACKGROUND for local HEAD + uncommitted diff.
#   scripts/runpod/podsuite.sh <label> [runs=4] [env prefix, e.g. 'BSIM_TUNE={...}']
# Each label gets its own pod worktree /root/w/<label> and target dir, so several variants run at
# once. Results land in /workspace/res/<label>.txt; read them with podget.sh. HEAD must be pushed.
set -e
here=$(cd "$(dirname "$0")" && pwd); cd "$here/../.."
L=$1; R=${2:-4}; ENVX=${3:-}
H=$(git rev-parse HEAD)
git add -N crates scenarios scripts 2>/dev/null || true  # include new files in the diff
TMPD=$(mktemp -d); trap 'rm -rf "$TMPD"' EXIT
git diff HEAD -- crates scenarios scripts > "$TMPD/d.patch"
P="$here/pod.py"
python3 "$P" "mkdir -p /workspace/res /root/w; [ -x ~/.cargo/bin/cargo ] || bash /workspace/bootstrap.sh >/dev/null 2>&1; cd /root/ebs && git fetch -q origin; rm -rf /root/w/$L; git worktree prune; git worktree add -q -f --detach /root/w/$L $H && echo wt-ok" 300 | grep -q wt-ok || { echo "worktree failed"; exit 1; }
# environment for the runs (e.g. BSIM_TUNE={"m_push":0.2}): written to a file and sourced, so
# JSON values need no shell quoting
: > "$TMPD/env.sh"
if [ -n "$ENVX" ]; then printf 'export %s=%q\n' "${ENVX%%=*}" "${ENVX#*=}" > "$TMPD/env.sh"; fi
python3 "$P" --put "$TMPD/env.sh" /root/w/$L.env >/dev/null
if [ -s "$TMPD/d.patch" ]; then
  python3 "$P" --put "$TMPD/d.patch" /root/w/$L.patch
  python3 "$P" "cd /root/w/$L && git apply /root/w/$L.patch && echo APPLIED\"\"_OK" 60 | grep -q APPLIED_OK || { echo "apply failed"; exit 1; }
fi
python3 "$P" "cd /root/w/$L && cat > run.sh <<'XX'
export PATH=\$HOME/.cargo/bin:\$PATH CARGO_TARGET_DIR=/root/tgt/$L
. /root/w/$L.env
cargo build --release -q 2>&1 | grep -E '^error' -A5
ls scenarios/*.json scenarios/tests/*.json | xargs -P8 -I{} sh -c '\$CARGO_TARGET_DIR/release/battlesim eval {} --runs $R 2>/dev/null | grep -o \"closeness): [0-9.]*\" | sed \"s|^|{} |\"' | sed 's|scenarios/||; s|closeness): ||' | sort > /workspace/res/$L.tmp
mv /workspace/res/$L.tmp /workspace/res/$L.txt
XX
nohup bash run.sh > /root/w/$L.log 2>&1 & echo started $L" 30 | tail -1
