#!/usr/bin/env bash
# Build the WASM engine and the scenario index for the web viewer.
set -euo pipefail
cd "$(dirname "$0")/.."
# the wasm target must be installed (rustup only adds the host target by default)
if command -v rustup >/dev/null 2>&1 && ! rustup target list --installed | grep -q '^wasm32-unknown-unknown$'; then
  echo "installing the wasm32-unknown-unknown target..."
  rustup target add wasm32-unknown-unknown
fi
if ! cargo build --release --target wasm32-unknown-unknown -p battlesim-wasm; then
  if [ "$(uname)" = "Darwin" ]; then
    cat >&2 <<'MSG'

Build failed. If the errors say "linking with `cc` failed" / "tapi error: malformed file" /
"unknown architecture arm64e...", the macOS linker is older than the SDK (build scripts are linked
for the Mac even when targeting wasm). Fix one of:
  softwareupdate --list   # install the Command Line Tools update, or reinstall them:
  sudo rm -rf /Library/Developer/CommandLineTools && xcode-select --install
  # or use an older installed SDK for now:
  ls /Library/Developer/CommandLineTools/SDKs/ && export SDKROOT=/Library/Developer/CommandLineTools/SDKs/MacOSX15.sdk
then: cargo clean && ./scripts/build_web.sh
MSG
  fi
  exit 1
fi
cp target/wasm32-unknown-unknown/release/battlesim_wasm.wasm web/battlesim.wasm
python3 - <<'PY'
import json, glob, os
out = []
for p in sorted(glob.glob('scenarios/*.json')) + sorted(glob.glob('scenarios/tests/*.json')):
    try:
        name = json.load(open(p))['name']
    except Exception as e:
        continue
    out.append({"path": "../" + p, "name": name})
json.dump(out, open('web/scenarios.json', 'w'), indent=1)
print(f"web/scenarios.json: {len(out)} scenarios")
PY
echo "Serve with: python3 -m http.server 8000  then open http://localhost:8000/web/"
