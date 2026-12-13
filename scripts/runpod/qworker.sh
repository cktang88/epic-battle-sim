#!/bin/bash
# Runs ON THE POD: a job queue so the pod stays busy. Jobs are files in /workspace/q/pending
# (written by podsuite.sh). Up to JOBS jobs run at once (default 1: one job already fills every core), each: worktree at its commit + patch, build (cached
# per commit+patch), eval of every scenario, results to /workspace/res/<label>.txt. Start once:
# nohup bash qworker.sh &  (podsuite.sh starts it if it is not running). Log: /workspace/q/worker.log

# Keep the full reports and publish a compact result only for a complete
# suite. eval prints the input scenarios in order, including the test cases.
summarize_eval() {
  local full=$1 runs=$2 seed0=$3
  shift 3
  awk -v d="$full" -v runs="$runs" -v seed0="$seed0" -v inputs="$*" '
    BEGIN { n=split(inputs, paths, " ") }
    /^=== SUITE/ { f=""; next }
    /^=== eval / {
      i++
      name=paths[i]; sub(/^scenarios\//, "", name)
      stem=name; sub(/^.*\//, "", stem); sub(/[.]json$/, "", stem)
      if (i > n || $3 != runs || $NF != "[" stem "]" || seen[name]++) exit 1
      key[i]=name; gsub(/\//, "_", name); f=d "/" name ".txt"
    }
    f {
      print > f
      if ($1 == "scoring" && $2 == "version:") {
        if (versions[i]++ || $3 !~ /^historical-v[0-9]+([.][0-9]+)*$/ || (version && version != $3)) exit 1
        version=$3
      }
      if ($1 == "BATTLE" && $2 == "FIDELITY") {
        if (scores[i]++ || $NF !~ /^[0-9]+([.][0-9]+)?%$/) exit 1
        sub(/%$/, "", $NF); if (0+$NF > 100) exit 1
        value[i]=$NF
      }
    }
    END {
      if (!n || i != n) exit 1
      for (j=1; j<=n; j++) if (versions[j] != 1 || scores[j] != 1) exit 1
      print "# scoring_version", version, "seed0", seed0, "runs", runs, "scenarios", n
      for (j=1; j<=n; j++) print key[j], value[j]
    }'
}

apply_job_patch() {
  # An empty path is an explicitly clean checkout. A named patch is required.
  if [[ -z $1 ]]; then return 0; fi
  if [[ ! -s $1 ]]; then echo "Missing or empty job patch: $1" >&2; return 1; fi
  git apply "$1"
}

# Allow offline fixture checks without starting the pod worker.
if [[ ${BASH_SOURCE[0]} != "$0" ]]; then return; fi
if [[ $1 == --summarize ]]; then shift; summarize_eval "$@"; exit $?; fi

Q=/workspace/q; W=/dev/shm/w; TGT=/root/tgt/shared; NCPU=$(nproc); JOBS=${JOBS:-1}
mkdir -p $Q/pending $Q/running $Q/done /workspace/res $W /root/bincache
export PATH=$HOME/.cargo/bin:$PATH
[ -x ~/.cargo/bin/cargo ] || bash /workspace/bootstrap.sh >> $Q/worker.log 2>&1
ME=$(md5sum < /workspace/qworker.sh)
log() { echo "$(date +%T) $*" >> $Q/worker.log; }

run_job() {   # $1 = job name (file in running/)
  local name=$1; . $Q/running/$name.job            # sets L H R (and optional PATCH, ENVF, SCEN, S0)
  log "start $L"
  # Older workers could cache a clean build after a failed git apply.
  local key=$(echo "checked $H $( [ -n "$PATCH" ] && [ -s "$PATCH" ] && md5sum < "$PATCH")" | md5sum | cut -c1-16)
  local BIN=/root/bincache/$key/battlesim tb=$(date +%s)
  # the worktree (sources only, in RAM) is still needed for scenarios/: a patch may change scenario data
  ( cd /root/ebs && flock /root/ebs.lock sh -c "git fetch -q origin; git worktree prune; rm -rf $W/$L; git worktree add -q -f --detach $W/$L $H" ) >> $Q/worker.log 2>&1
  cd $W/$L || { mv $Q/running/$name.job $Q/done/; return; }
  [ -n "$ENVF" ] && [ -s "$ENVF" ] && . "$ENVF"
  # one build at a time (shared target dir keeps dependencies compiled; /dev/shm is noexec on RunPod).
  # A/B base and variant differ only in BSIM_TUNE, so the second finds the binary cached.
  if ! apply_job_patch "$PATCH" >> $Q/worker.log 2>&1 ||
     ! flock /root/build.lock sh -c "[ -x $BIN ] || { CARGO_TARGET_DIR=$TGT cargo build --release -q -p battlesim-cli && mkdir -p /root/bincache/$key && cp $TGT/release/battlesim $BIN.tmp && mv $BIN.tmp $BIN; }" >> $Q/worker.log 2>&1; then
    echo "BUILD_FAILED see worker.log" > /workspace/res/$L.txt; log "BUILD_FAILED $L"
    cd /; rm -rf $W/$L; mv $Q/running/$name.job $Q/done/; return
  fi
  local te=$(date +%s); log "built $L in $((te-tb))s (key $key)"
  rm -rf /workspace/res/$L.full; mkdir -p /workspace/res/$L.full; export FULLD=/workspace/res/$L.full BIN
  # one process for the whole suite: every (scenario, seed) run shares one rayon pool (battlesim eval with several
  # scenarios), so all cores stay busy until the last run; the output is split back into one file per scenario
  local -a scenarios=( ${SCEN:-scenarios/*.json scenarios/tests/*.json} )
  export RAYON_NUM_THREADS=$NCPU
  if ! (set -o pipefail
    nice "$BIN" eval "${scenarios[@]}" --runs "$R" --seed0 "${S0:-0}" 2>> "$Q/worker.log" |
      summarize_eval "$FULLD" "$R" "${S0:-0}" "${scenarios[@]}" > "/workspace/res/$L.tmp"
  ); then
    echo "EVAL_FAILED see worker.log" > "/workspace/res/$L.tmp"
    log "EVAL_FAILED $L"
  fi
  mv /workspace/res/$L.tmp /workspace/res/$L.txt
  cd /; rm -rf $W/$L; ( cd /root/ebs && flock /root/ebs.lock git worktree prune )
  mv $Q/running/$name.job $Q/done/
  log "done $L (eval $(( $(date +%s) - te ))s)"
  ls -dt /root/bincache/*/ 2>/dev/null | tail -n +41 | xargs -r rm -rf
}

while true; do
  # a new version of this script was uploaded (podsuite.sh): restart into it once running jobs finish
  if [ "$(md5sum < /workspace/qworker.sh)" != "$ME" ]; then wait; exec bash /workspace/qworker.sh; fi
  if [ $(jobs -rp | wc -l) -ge $JOBS ]; then sleep 2; continue; fi
  job=$(ls $Q/pending/*.job 2>/dev/null | head -1)
  if [ -z "$job" ]; then sleep 3; continue; fi
  use=$(df --output=pcent / | tail -1 | tr -dc 0-9)
  if [ "${use:-0}" -gt 80 ] && [ $(jobs -rp | wc -l) -eq 0 ]; then
    log "disk ${use}% - cleaning"; rm -rf $TGT /root/bincache/*; rm -rf ~/.cargo/registry/cache ~/.cargo/git/checkouts
  fi
  name=$(basename "$job" .job); mv "$job" $Q/running/ || continue
  ( run_job $name ) &
  sleep 1
done
