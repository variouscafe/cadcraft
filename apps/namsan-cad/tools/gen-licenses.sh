#!/bin/bash
# Regenerates assets/licenses.txt (the in-app open-source licenses screen). Run after changing
# dependencies. Usage: tools/gen-licenses.sh [craft-fonts-checkout]
set -euo pipefail
cd "$(dirname "$0")/.."
REPO=$(cd ../.. && pwd)
FONTS=${1:-$HOME/workspace/craft-fonts}
TREE=$(mktemp)
(cd "$REPO" && cargo tree -p namsan-cad --target aarch64-linux-android -e normal --prefix none --format "{p}|{l}" 2>/dev/null | sed 's/ (\*)$//; s/ (proc-macro)//' | sort -u) > "$TREE"
python3 -I tools/gen-licenses.py "$REPO" "$FONTS/fonts/nanum-gothic/OFL.txt" "$TREE" assets/licenses.txt
rm -f "$TREE"
