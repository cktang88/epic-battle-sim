#!/bin/bash
# Display a single result or compare two complete versioned suites.
set -e
here=$(cd "$(dirname "$0")" && pwd)
if [[ $# -lt 1 || $# -gt 2 ]]; then echo "usage: podget.sh LABEL [VARIANT]" >&2; exit 2; fi
for label in "$@"; do
  [[ $label =~ ^[[:alnum:]_.-]+$ ]] || { echo "Invalid result label" >&2; exit 2; }
done
if [[ $# == 1 ]]; then
  python3 "$here/pod.py" "cat /workspace/res/$1.txt 2>/dev/null || echo pending" 30
else
  tmp=$(mktemp -d)
  trap 'rm -rf "$tmp"' EXIT
  python3 "$here/pod.py" "cat /workspace/res/$1.txt" 30 > "$tmp/base"
  python3 "$here/pod.py" "cat /workspace/res/$2.txt" 30 > "$tmp/variant"
  python3 "$here/paired_scores.py" "$tmp/base" "$tmp/variant"
fi
