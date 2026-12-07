#!/bin/bash
# Regenerates the launcher icon resources and icon/namsan-tower.svg from tools/gen-icons.py.
set -euo pipefail
cd "$(dirname "$0")/.."
python3 -I tools/gen-icons.py "$PWD"
