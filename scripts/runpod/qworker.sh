#!/bin/bash
# Runs ON THE POD: a job queue so the pod stays busy. Jobs are files in /workspace/q/pending
# (written by podsuite.sh); each is run in turn: worktree at its commit + patch, build, whole suite
# 8-way, results to /workspace/res/<label>.txt. Start once: nohup bash qworker.sh &  (podsuite.sh
# starts it if it is not running). Log: /workspace/q/worker.log
Q=/workspace/q; mkdir -p $Q/pending $Q/running $Q/done /workspace/res /root/w
export PATH=$HOME/.cargo/bin:$PATH
[ -x ~/.cargo/bin/cargo ] || bash /workspace/bootstrap.sh >> $Q/worker.log 2>&1
ME=$(md5sum < /workspace/qworker.sh)
while true; do
  # a new version of this script was uploaded (podsuite.sh): restart into it between jobs
  [ "$(md5sum < /workspace/qworker.sh)" != "$ME" ] && exec bash /workspace/qworker.sh
  job=$(ls $Q/pending/*.job 2>/dev/null | head -1)
  if [ -z "$job" ]; then sleep 3; continue; fi
  # keep the (small, ephemeral) root disk from filling: drop stale build dirs and cargo caches
  use=$(df --output=pcent / | tail -1 | tr -dc 0-9)
  if [ "${use:-0}" -gt 80 ]; then
    echo "$(date +%T) disk ${use}% - cleaning" >> $Q/worker.log
    rm -rf /root/tgt/* /root/w/*; ( cd /root/ebs && git worktree prune )
    rm -rf ~/.cargo/registry/cache ~/.cargo/git/checkouts /root/ebs/target
  fi
  name=$(basename "$job" .job); mv "$job" $Q/running/
  . $Q/running/$name.job            # sets L H R (and optional PATCH, ENVF, SCEN)
  echo "$(date +%T) start $L" >> $Q/worker.log
  ( cd /root/ebs && git fetch -q origin; rm -rf /root/w/$L; git worktree prune; git worktree add -q -f --detach /root/w/$L $H ) >> $Q/worker.log 2>&1
  cd /root/w/$L || { mv $Q/running/$name.job $Q/done/; continue; }
  [ -n "$PATCH" ] && [ -s "$PATCH" ] && git apply "$PATCH" >> $Q/worker.log 2>&1
  [ -n "$ENVF" ] && [ -s "$ENVF" ] && . "$ENVF"
  # one shared target dir (jobs run one at a time): dependencies stay compiled between jobs; only the
  # sim crates rebuild. Build just the CLI (the wasm crate is not needed for evals).
  export CARGO_TARGET_DIR=/root/tgt/shared
  tb=$(date +%s)
  if ! cargo build --release -q -p battlesim-cli >> $Q/worker.log 2>&1; then
    echo "BUILD_FAILED see worker.log" > /workspace/res/$L.txt
    echo "$(date +%T) BUILD_FAILED $L" >> $Q/worker.log
    unset PATCH ENVF SCEN BSIM_TUNE; cd /; rm -rf /root/w/$L; ( cd /root/ebs && git worktree prune )
    mv $Q/running/$name.job $Q/done/; continue
  fi
  te=$(date +%s); echo "$(date +%T) built $L in $((te-tb))s" >> $Q/worker.log
  # full eval output (checkpoint tables) per scenario in /workspace/res/<label>.full/ (podfull.sh)
  rm -rf /workspace/res/$L.full; mkdir -p /workspace/res/$L.full; export FULLD=/workspace/res/$L.full
  # 8 evals at a time, one thread each (8 x rayon-8 = 64 threads thrashed 8 cores)
  export RAYON_NUM_THREADS=1
  ls ${SCEN:-scenarios/*.json scenarios/tests/*.json} | xargs -P8 -I{} sh -c "o=\$FULLD/\$(echo {} | sed 's|scenarios/||; s|/|_|g'); \$CARGO_TARGET_DIR/release/battlesim eval {} --runs $R --seed0 ${S0:-0} 2>/dev/null > \$o.txt; grep -o 'closeness): [0-9.]*' \$o.txt | sed 's|^|{} |'" | sed 's|scenarios/||; s|closeness): ||' | sort > /workspace/res/$L.tmp
  mv /workspace/res/$L.tmp /workspace/res/$L.txt
  unset PATCH ENVF SCEN BSIM_TUNE S0
  cd /; rm -rf /root/w/$L; ( cd /root/ebs && git worktree prune )
  mv $Q/running/$name.job $Q/done/
  echo "$(date +%T) done $L (eval $(( $(date +%s) - te ))s)" >> $Q/worker.log
done
