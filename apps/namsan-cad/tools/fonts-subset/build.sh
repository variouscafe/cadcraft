#!/bin/bash
# Builds a small CRAFT_FONTS_DIR checkout (manifest + subset fonts) for the Android app.
# Usage: tools/fonts-subset/build.sh [craft-fonts-checkout]   -> prints the output dir
# Needs python3 with fonttools (pip install fonttools brotli). Output: apps/namsan-cad/target-fonts/
set -euo pipefail
cd "$(dirname "$0")/../.."
SRC=${1:-$HOME/workspace/craft-fonts}
OUT=$PWD/target-fonts
PY=${PYTHON:-python3}
if ! "$PY" -c "import fontTools, brotli" 2>/dev/null; then
  "$PY" -m venv tools/fonts-subset/.venv
  tools/fonts-subset/.venv/bin/pip install -q fonttools brotli
  PY=$PWD/tools/fonts-subset/.venv/bin/python3
fi
rm -rf "$OUT"; mkdir -p "$OUT/fonts/nanum-gothic"
"$PY" - "$SRC/fonts/nanum-gothic/NanumGothic-Regular.ttf" "$OUT/fonts/nanum-gothic/NanumGothic-Regular.ttf" <<'PYEOF'
import sys
from fontTools import subset
src, dst = sys.argv[1:3]
chars = set(chr(c) for c in range(0x20, 0x7F))
# KS X 1001: the 2350 common Hangul syllables plus its symbols, and Hangul jamo.
for hi in range(0xB0, 0xC9):
    for lo in range(0xA1, 0xFF):
        try: chars.add(bytes([hi, lo]).decode("cp949"))
        except UnicodeDecodeError: pass
for hi in range(0xA1, 0xB0):
    for lo in range(0xA1, 0xFF):
        try: chars.add(bytes([hi, lo]).decode("cp949"))
        except UnicodeDecodeError: pass
chars.update(chr(c) for c in range(0x3131, 0x3164))
opts = subset.Options(); opts.layout_features = ["*"]; opts.notdef_outline = True; opts.name_IDs = ["*"]
font = subset.load_font(src, opts)
s = subset.Subsetter(opts); s.populate(text="".join(sorted(chars))); s.subset(font)
subset.save_font(font, dst, opts)
PYEOF
cp "$SRC/fonts/nanum-gothic/OFL.txt" "$OUT/fonts/nanum-gothic/OFL.txt"
echo "NanumGothic | Regular | fonts/nanum-gothic/NanumGothic-Regular.ttf | Hang,Kore | OFL-1.1 | fonts/nanum-gothic/OFL.txt | subset | subset of craft-fonts nanum-gothic" > "$OUT/fonts/manifest.txt"
ls -la "$OUT/fonts/nanum-gothic"
echo "$OUT"
