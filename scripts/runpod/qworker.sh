#!/bin/bash
# Runs ON THE POD: a job queue so the pod stays busy. Jobs are files in /workspace/q/pending
# (written by podsuite.sh); each is run in turn: worktree at its commit + patch, build, whole suite
# on every core, results to /workspace/res/<label>.txt. Start once: nohup bash qworker.sh &  (podsuite.sh
# starts it if it is not running). Log: /workspace/q/worker.log
Q=/workspace/q; W=/dev/shm/w; TGT=/root/tgt/shared; NCPU=$(nproc)
mkdir -p $Q/pending $Q/running $Q/done /workspace/res $W /root/bincache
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
    rm -rf $TGT $W/* /root/bincache/*; ( cd /root/ebs && git worktree prune )
    rm -rf ~/.cargo/registry/cache ~/.cargo/git/checkouts /root/ebs/target
  fi
  name=$(basename "$job" .job); mv "$job" $Q/running/
  . $Q/running/$name.job            # sets L H R (and optional PATCH, ENVF, SCEN)
  echo "$(date +%T) start $L" >> $Q/worker.log
  # binary cache: one build per (commit, patch). A/B base and variant jobs differ only in BSIM_TUNE, so the
  # second one, and any re-run, skips the build. Builds run in a shared target dir on the root disk (/dev/shm is noexec on RunPod; worktrees, source only, live there).
  key=$(echo "$H $( [ -n "$PATCH" ] && [ -s "$PATCH" ] && md5sum < "$PATCH")" | md5sum | cut -c1-16)
  BIN=/root/bincache/$key/battlesim; tb=$(date +%s)
  # the worktree is still needed for scenarios/ (a patch may change scenario data)
  ( cd /root/ebs && git fetch -q origin; rm -rf $W/$L; git worktree prune; git worktree add -q -f --detach $W/$L $H ) >> $Q/worker.log 2>&1
  cd $W/$L || { mv $Q/running/$name.job $Q/done/; continue; }
  [ -n "$PATCH" ] && [ -s "$PATCH" ] && git apply "$PATCH" >> $Q/worker.log 2>&1
  [ -n "$ENVF" ] && [ -s "$ENVF" ] && . "$ENVF"
  if [ ! -x "$BIN" ]; then
    export CARGO_TARGET_DIR=$TGT
    if ! cargo build --release -q -p battlesim-cli >> $Q/worker.log 2>&1; then
      echo "BUILD_FAILED see worker.log" > /workspace/res/$L.txt
      echo "$(date +%T) BUILD_FAILED $L" >> $Q/worker.log
      unset PATCH ENVF SCEN BSIM_TUNE; cd /; rm -rf $W/$L; ( cd /root/ebs && git worktree prune )
      mv $Q/running/$name.job $Q/done/; continue
    fi
    mkdir -p /root/bincache/$key && cp $TGT/release/battlesim $BIN
    # keep the newest 40 binaries
    ls -dt /root/bincache/*/ | tail -n +41 | xargs -r rm -rf
  fi
  te=$(date +%s); echo "$(date +%T) built $L in $((te-tb))s (key $key)" >> $Q/worker.log
  # full eval output (checkpoint tables) per scenario in /workspace/res/<label>.full/ (podfull.sh)
  rm -rf /workspace/res/$L.full; mkdir -p /workspace/res/$L.full; export FULLD=/workspace/res/$L.full
  # fill every core: N scenarios run side by side, each with its runs spread over NCPU/N rayon threads
  # (one scenario x 16 runs uses 16 threads; 18 scenarios x 4 runs use 1 thread each, 16 at a time)
  list=$(ls ${SCEN:-scenarios/*.json scenarios/tests/*.json}); ns=$(echo "$list" | wc -l)
  th=$(( NCPU / ns )); [ $th -lt 1 ] && th=1; [ $th -gt $R ] && th=$R; P=$(( NCPU / th ))
  export RAYON_NUM_THREADS=$th BIN
  echo "$list" | xargs -P$P -I{} sh -c "o=\$FULLD/\$(echo {} | sed 's|scenarios/||; s|/|_|g'); \$BIN eval {} --runs $R --seed0 ${S0:-0} 2>/dev/null > \$o.txt; grep -o 'closeness): [0-9.]*' \$o.txt | sed 's|^|{} |'" | sed 's|scenarios/||; s|closeness): ||' | sort > /workspace/res/$L.tmp
  mv /workspace/res/$L.tmp /workspace/res/$L.txt
  unset PATCH ENVF SCEN BSIM_TUNE S0
  cd /; rm -rf $W/$L; ( cd /root/ebs && git worktree prune )
  mv $Q/running/$name.job $Q/done/
  echo "$(date +%T) done $L (eval $(( $(date +%s) - te ))s)" >> $Q/worker.log
done
