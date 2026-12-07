#!/bin/bash
# Regenerates assets/licenses.txt (the in-app open-source licenses screen) in the style of
# cargo-about: every shipped crate with its copyright lines, each distinct licence text once.
# Run after changing dependencies. Needs the crates downloaded (a build does that).
# Usage: tools/gen-licenses.sh [craft-fonts-checkout]
set -euo pipefail
cd "$(dirname "$0")/.."
REPO=$(cd ../.. && pwd)
FONTS=${1:-$HOME/workspace/craft-fonts}
TMP=$(mktemp -d)
trap 'rm -rf "$TMP"' EXIT
(cd "$REPO" && cargo tree -p namsan-cad --target aarch64-linux-android -e normal --prefix none --format "{p}|{l}" 2>/dev/null | sed 's/ (\*)$//; s/ (proc-macro)//' | sort -u) > "$TMP/tree.txt"
(cd "$REPO" && cargo metadata --format-version 1 --filter-platform aarch64-linux-android --locked 2>/dev/null) > "$TMP/meta.json"
python3 -I tools/gen-licenses.py "$REPO" "$FONTS/fonts/nanum-gothic/OFL.txt" "$TMP/tree.txt" "$TMP/meta.json" assets/licenses.txt
