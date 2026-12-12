#!/bin/bash
# Runs ON THE POD: a job queue so the pod stays busy. Jobs are files in /workspace/q/pending
# (written by podsuite.sh). Up to JOBS jobs run at once (default 1: one job already fills every core), each: worktree at its commit + patch, build (cached
# per commit+patch), eval of every scenario, results to /workspace/res/<label>.txt. Start once:
# nohup bash qworker.sh &  (podsuite.sh starts it if it is not running). Log: /workspace/q/worker.log
Q=/workspace/q; W=/dev/shm/w; TGT=/root/tgt/shared; NCPU=$(nproc); JOBS=${JOBS:-1}
mkdir -p $Q/pending $Q/running $Q/done /workspace/res $W /root/bincache
export PATH=$HOME/.cargo/bin:$PATH
[ -x ~/.cargo/bin/cargo ] || bash /workspace/bootstrap.sh >> $Q/worker.log 2>&1
ME=$(md5sum < /workspace/qworker.sh)
log() { echo "$(date +%T) $*" >> $Q/worker.log; }

run_job() {   # $1 = job name (file in running/)
  local name=$1; . $Q/running/$name.job            # sets L H R (and optional PATCH, ENVF, SCEN, S0)
  log "start $L"
  local key=$(echo "$H $( [ -n "$PATCH" ] && [ -s "$PATCH" ] && md5sum < "$PATCH")" | md5sum | cut -c1-16)
  local BIN=/root/bincache/$key/battlesim tb=$(date +%s)
  # the worktree (sources only, in RAM) is still needed for scenarios/: a patch may change scenario data
  ( cd /root/ebs && flock /root/ebs.lock sh -c "git fetch -q origin; git worktree prune; rm -rf $W/$L; git worktree add -q -f --detach $W/$L $H" ) >> $Q/worker.log 2>&1
  cd $W/$L || { mv $Q/running/$name.job $Q/done/; return; }
  [ -n "$PATCH" ] && [ -s "$PATCH" ] && git apply "$PATCH" >> $Q/worker.log 2>&1
  [ -n "$ENVF" ] && [ -s "$ENVF" ] && . "$ENVF"
  # one build at a time (shared target dir keeps dependencies compiled; /dev/shm is noexec on RunPod).
  # A/B base and variant differ only in BSIM_TUNE, so the second finds the binary cached.
  if ! flock /root/build.lock sh -c "[ -x $BIN ] || { CARGO_TARGET_DIR=$TGT cargo build --release -q -p battlesim-cli && mkdir -p /root/bincache/$key && cp $TGT/release/battlesim $BIN.tmp && mv $BIN.tmp $BIN; }" >> $Q/worker.log 2>&1; then
    echo "BUILD_FAILED see worker.log" > /workspace/res/$L.txt; log "BUILD_FAILED $L"
    cd /; rm -rf $W/$L; mv $Q/running/$name.job $Q/done/; return
  fi
  local te=$(date +%s); log "built $L in $((te-tb))s (key $key)"
  rm -rf /workspace/res/$L.full; mkdir -p /workspace/res/$L.full; export FULLD=/workspace/res/$L.full BIN
  # one process for the whole suite: every (scenario, seed) run shares one rayon pool (battlesim eval with several
  # scenarios), so all cores stay busy until the last run; the output is split back into one file per scenario
  local list=$(ls ${SCEN:-scenarios/*.json scenarios/tests/*.json})
  export RAYON_NUM_THREADS=$NCPU
  nice $BIN eval $list --runs $R --seed0 ${S0:-0} 2>/dev/null | awk -v d=$FULLD '/^=== SUITE/{f=""} /^=== eval /{f=$NF; gsub(/[][]/,"",f)} f{print > (d "/" f ".txt")}'
  for x in $list; do k=$(basename $x .json); o=$FULLD/$(echo $x | sed 's|scenarios/||; s|/|_|g' | sed 's|\.json$||')
    [ -f $FULLD/$k.txt ] && [ $FULLD/$k.txt != $o.json.txt ] && mv $FULLD/$k.txt $o.json.txt
    # Use the final score for both legacy and outcome-limited reports.
    awk -v scenario="$x" '$1 == "BATTLE" && $2 == "FIDELITY" && $NF ~ /^[0-9]+([.][0-9]+)?%$/ {
      sub(/%$/, "", $NF)
      print scenario, $NF
      exit
    }' "$o.json.txt" 2>/dev/null
  done | sed 's|scenarios/||' | sort > /workspace/res/$L.tmp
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
