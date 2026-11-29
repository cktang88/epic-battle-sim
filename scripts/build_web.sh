#!/usr/bin/env bash
# Build the WASM engine and the scenario index for the web viewer.
set -euo pipefail
cd "$(dirname "$0")/.."
cargo build --release --target wasm32-unknown-unknown -p battlesim-wasm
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
