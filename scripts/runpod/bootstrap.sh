#!/bin/bash
# Runs ON THE POD. Re-creates the toolchain on the root disk (wiped when the pod stops; the
# /workspace volume persists but is a FUSE mount that cannot execute binaries).
#   bash /workspace/bootstrap.sh [git-rev]
set -e
[ -x ~/.cargo/bin/cargo ] || (curl -sSf https://sh.rustup.rs | sh -s -- -y -q --profile minimal)
export CARGO_TARGET_DIR=/root/tgt/shared
[ -d /root/ebs ] || git clone -q https://github.com/cktang88/epic-battle-sim /root/ebs
cd /root/ebs && git fetch -q origin && git checkout -q -f "${1:-origin/main}"
~/.cargo/bin/cargo build --release -q -p battlesim-cli
ls -la $CARGO_TARGET_DIR/release/battlesim
