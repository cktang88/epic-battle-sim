#!/usr/bin/env bash
# Build the engine used by the annotated Cowpens, Thermopylae and Cannae films.
# Cache outside the normal release and dev targets. Print only the binary path.
set -euo pipefail
cd "$(dirname "$0")/../.."
revision=${1:-3792731a31465aaf5a6092b47ea907ce2925598a}
if ! rev=$(git rev-parse --verify --quiet --end-of-options "$revision^{commit}"); then
    echo "Reference revision $revision missing. Use a clone with history or supply BSIM pointing to that build." >&2
    exit 1
fi
cache="$PWD/target/replay/$rev"
cli="$cache/fastrel/battlesim"
if [[ ! -x "$cli" ]]; then
    mkdir -p "$cache"
    source_dir=$(mktemp -d "$cache/source.XXXXXXXX")
    git archive "$rev" Cargo.lock Cargo.toml crates | tar -x -C "$source_dir"
    cargo build --manifest-path "$source_dir/Cargo.toml" --target-dir "$cache" \
        --profile fastrel --locked -p battlesim-cli -j 2 >&2
fi
printf '%s\n' "$cli"
