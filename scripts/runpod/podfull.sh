#!/bin/bash
# Full eval output (checkpoint pass rates) of one scenario from a finished pod suite.
#   podfull.sh <label> <scenario, e.g. cannae or tests_horse_archers_vs_legion> [grep pattern]
here=$(cd "$(dirname "$0")" && pwd)
python3 "$here/pod.py" "cat /workspace/res/$1.full/$2.json.txt 2>/dev/null || echo 'no full output (suite not finished, or run before full outputs were kept)'" 60 | grep -vE 'stty|__E''ND' | grep -E "${3:-.}"
